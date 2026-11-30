//! CPU reference. Photo-derived geometry and masks are estimates, not scans.
use image::{ImageBuffer, Luma, RgbImage, GrayImage, DynamicImage, ImageFormat};
use rayon::prelude::*;
use serde::{Serialize,Deserialize};
use std::io::{Cursor,Write};
use std::collections::BTreeMap;

pub const VERSION: &str = "0.1.0";
pub const CHANNELS: [&str;6] = ["albedo","normal","roughness","metallic","ao","height"];
pub const CATEGORIES: [&str;13] = ["madeira","granito","pedra","ferro_forjado","aco","couro","tecido","neve","gelo","terra","lama","musgo","pele_humana"];
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Config {
 pub name:String,pub category:String,pub resolution:u32,pub normal_convention:String,
 pub physical_scale_meters:f32,pub physical_displacement_mm:f32,pub roughness:f32,pub wetness:f32,
 pub oxidation:f32,pub wear:f32,pub micro_detail:f32,pub delight_intensity:f32,pub seamless:bool,
 pub seamless_offset_blend:bool,pub geometry_mode:String,
}
impl Config {
 pub fn validate(&self)->Result<(),String>{
  if !CATEGORIES.contains(&self.category.as_str()) || ![1024,2048,4096].contains(&self.resolution) {return Err("Categoria ou resolução inválida".into())}
  if !["DirectX","OpenGL"].contains(&self.normal_convention.as_str()) || !["flat","estimated"].contains(&self.geometry_mode.as_str()){return Err("Convenção ou modo geométrico inválido".into())}
  for (n,v,max) in [("roughness",self.roughness,100.),("wetness",self.wetness,100.),("oxidation",self.oxidation,100.),("wear",self.wear,100.),("microDetail",self.micro_detail,100.),("delightIntensity",self.delight_intensity,100.),("displacement",self.physical_displacement_mm,1000.)] {if !v.is_finite() || v<0. || v>max{return Err(format!("Valor inválido: {n}"))}}
  if !self.physical_scale_meters.is_finite() || !(0.01..=100.).contains(&self.physical_scale_meters){return Err("Escala física inválida".into())}
  if self.name.trim().is_empty() || self.name.len()>512{return Err("Nome inválido".into())} Ok(())
 }
}
#[derive(Clone)] pub struct Maps {pub size:u32,pub albedo:Vec<u8>,pub normal:Vec<u8>,pub roughness:Vec<u8>,pub metallic:Vec<u8>,pub ao:Vec<u8>,pub height:Vec<u16>}
#[derive(Serialize)] #[serde(rename_all="camelCase")] pub struct Stats {pub min:f64,pub max:f64,pub mean:f64,pub histogram:Vec<u64>,pub seam_x_rmse:f64,pub seam_y_rmse:f64,pub interior_x_rmse:f64,pub interior_y_rmse:f64}
#[derive(Serialize)] #[serde(rename_all="camelCase")] pub struct Audit {pub channels:BTreeMap<String,Stats>,pub metallic_zero_pct:f64,pub metallic_one_pct:f64,pub normal_mean_tilt_deg:f64,pub normal_max_length_error:f64,pub albedo_height_correlation:Option<f64>}
fn clamp(v:f32)->f32{v.clamp(0.,1.)} fn byte(v:f32)->u8{(clamp(v)*255.).round() as u8}
fn linear(v:f32)->f32{if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}}
fn srgb(v:f32)->f32{let v=clamp(v);if v<=0.0031308{12.92*v}else{1.055*v.powf(1./2.4)-0.055}}
fn lum(p:&[u8])->f32{0.2126*linear(p[0] as f32/255.)+0.7152*linear(p[1] as f32/255.)+0.0722*linear(p[2] as f32/255.)}
fn at(x:isize,n:usize,wrap:bool)->usize{if wrap{x.rem_euclid(n as isize) as usize}else{x.clamp(0,n as isize-1) as usize}}
// Separable box filter via sliding window, O(pixels) independent of radius.
fn blur(src:&[f32],n:usize,r:usize,wrap:bool)->Vec<f32>{let mut tmp=vec![0.;n*n];let mut out=vec![0.;n*n];let den=(2*r+1) as f64;
 tmp.par_chunks_mut(n).enumerate().for_each(|(y,row)|{let mut sum=0f64;for k in -(r as isize)..=r as isize{sum+=src[y*n+at(k,n,wrap)] as f64;}for x in 0..n{row[x]=(sum/den) as f32;sum+=src[y*n+at(x as isize+r as isize+1,n,wrap)] as f64-src[y*n+at(x as isize-r as isize,n,wrap)] as f64;}});
 // Transpose to run contiguous row-wise windows.
 let trans:Vec<f32>=(0..n*n).into_par_iter().map(|i|tmp[(i%n)*n+i/n]).collect();
 out.par_chunks_mut(n).enumerate().for_each(|(x,row)|{let mut sum=0f64;for k in -(r as isize)..=r as isize{sum+=trans[x*n+at(k,n,wrap)] as f64;}for y in 0..n{row[y]=(sum/den) as f32;sum+=trans[x*n+at(y as isize+r as isize+1,n,wrap)] as f64-trans[x*n+at(y as isize-r as isize,n,wrap)] as f64;}});
 (0..n*n).into_par_iter().map(|i|out[(i%n)*n+i/n]).collect()
}
// Edge feather on source BEFORE deriving all channels. Conservative; may blur motifs.
fn repair_edges(rgb:&mut [u8],n:usize){let band=(n/32).max(1);for y in 0..n{for i in 0..band{let a=(y*n+i)*3;let b=(y*n+n-1-i)*3;let w=0.5*(1.-i as f32/band as f32);for c in 0..3{let l=rgb[a+c] as f32;let r=rgb[b+c] as f32;rgb[a+c]=(l+(r-l)*w).round() as u8;rgb[b+c]=(r+(l-r)*w).round() as u8;}}}for x in 0..n{for i in 0..band{let a=(i*n+x)*3;let b=((n-1-i)*n+x)*3;let w=0.5*(1.-i as f32/band as f32);for c in 0..3{let l=rgb[a+c] as f32;let r=rgb[b+c] as f32;rgb[a+c]=(l+(r-l)*w).round() as u8;rgb[b+c]=(r+(l-r)*w).round() as u8;}}}}
fn normals(h:&[u16],n:usize,c:&Config,mm:f32)->Vec<u8>{let step=c.physical_scale_meters/n as f32;let amp=mm/1000.;let mut v=vec![0;n*n*3];v.par_chunks_mut(3).enumerate().for_each(|(i,p)|{let x=i%n;let y=i/n;let s=|dx:isize,dy:isize|h[at(y as isize+dy,n,c.seamless)*n+at(x as isize+dx,n,c.seamless)] as i32;
  // Sobel on exact u16 differences (|sum| <= 4*65535 fits f32 exactly): a direction with no height change yields exactly 0, hence byte 128.
  let gx=(s(1,-1)-s(-1,-1))+2*(s(1,0)-s(-1,0))+(s(1,1)-s(-1,1));let gy=(s(-1,1)-s(-1,-1))+2*(s(0,1)-s(0,-1))+(s(1,1)-s(1,-1));
  let k=amp/(8.*step*65535.);let dx=gx as f32*k;let dy=gy as f32*k;let ny=if c.normal_convention=="DirectX"{-dy}else{dy};let len=(1.+dx*dx+ny*ny).sqrt();p[0]=byte(0.5-0.5*dx/len);p[1]=byte(0.5+0.5*ny/len);p[2]=byte(0.5+0.5/len);});v}
impl Maps {
 pub fn synthetic(c:&Config,id:&str)->Result<Self,String>{c.validate()?;let n=c.resolution as usize;let count=n*n;let metal=if id=="polished_metal"{255}else{0};let col=if metal==255{230}else{128};let mut m=Self{size:c.resolution,albedo:vec![col;count*3],normal:vec![0;count*3],roughness:vec![if metal==255{13}else{128};count],metallic:vec![metal;count],ao:vec![255;count],height:vec![32768;count]};
 match id {"polished_metal"|"flat_dielectric"|"flat_normal"=>{},"roughness_steps"=>{for i in 0..count{m.roughness[i]=[0,64,128,191,255][(i%n)*5/n];}},"step_wave_height"|"sine_wave"=>{for i in 0..count{let x=(i%n) as f32/n as f32; m.height[i]=((0.5+0.45*(x*std::f32::consts::TAU*4.).sin())*65535.).round() as u16;}},"periodic_grid"=>{for i in 0..count{let a=if ((i%n)*8/n+(i/n)*8/n)%2==0{80}else{190};m.albedo[i*3..i*3+3].fill(a);}},"flat_pigment"=>{for i in 0..count{let a=if (i%n)*8/n%2==0{45}else{225};m.albedo[i*3..i*3+3].fill(a);}},"oxidation_mask"=>{for i in 0..count{let rust=i%n>=n*3/4;m.metallic[i]=if rust{0}else{255};m.roughness[i]=if rust{210}else{76};m.albedo[i*3..i*3+3].copy_from_slice(if rust{&[150,70,35]}else{&[200,200,200]});}},_=>return Err("Teste sintético desconhecido".into())};
 let mm=if id=="step_wave_height"||id=="sine_wave"{c.physical_displacement_mm}else{0.};m.normal=normals(&m.height,n,c,mm);Ok(m)}
 pub fn from_image(c:&Config,bytes:&[u8])->Result<Self,String>{c.validate()?;if bytes.len()>100*1024*1024{return Err("Arquivo maior que 100 MiB".into())}let reader=image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e|e.to_string())?;let (w,h)=reader.into_dimensions().map_err(|e|e.to_string())?;if w==0||h==0||w>8192||h>8192{return Err("Dimensões de origem inválidas (máximo 8192)".into())}let img=image::load_from_memory(bytes).map_err(|e|e.to_string())?;if w!=h{return Err("Use uma imagem quadrada; não esticamos automaticamente".into())}let n=c.resolution as usize;let count=n*n;let mut rgb=img.resize_exact(c.resolution,c.resolution,image::imageops::FilterType::Lanczos3).to_rgb8().into_raw();if c.seamless&&c.seamless_offset_blend{repair_edges(&mut rgb,n)}
 let mut l:Vec<f32>=rgb.par_chunks(3).map(lum).collect();if c.delight_intensity>0.{let low=blur(&l,n,n/32,c.seamless);let mean=l.iter().map(|v|*v as f64).sum::<f64>()/count as f64;let strength=c.delight_intensity/100.;rgb.par_chunks_mut(3).enumerate().for_each(|(i,p)|{let gain=(mean as f32/low[i].max(0.02)).clamp(0.5,2.);let gain=1.+strength*(gain-1.);for v in p.iter_mut(){*v=byte(srgb(linear(*v as f32/255.)*gain));}});l=rgb.par_chunks(3).map(lum).collect();}
 let flat=c.geometry_mode=="flat"||c.physical_displacement_mm==0.;let height:Vec<u16>=if flat{vec![32768;count]}else{let a=blur(&l,n,(n/512).max(1),c.seamless);let b=blur(&l,n,(n/32).max(2),c.seamless);let micro=c.micro_detail/100.;(0..count).into_par_iter().map(|i|{let estimate=(a[i]-b[i])*0.8+(l[i]-a[i])*micro*0.3; (clamp(0.5+estimate)*65535.).round() as u16}).collect()};
 let is_metal=c.category=="aco"||c.category=="ferro_forjado";let metallic:Vec<u8>=rgb.par_chunks(3).map(|p|{if !is_metal{0}else{let r=p[0] as f32/255.;let g=p[1] as f32/255.;let b=p[2] as f32/255.;let rust=(r-b>0.12 && r-g>0.045 && r>0.18) && c.oxidation>0.;if rust{0}else{255}}}).collect();
 let roughness=metallic.par_iter().map(|m|{let rust=is_metal&&*m==0;byte(c.roughness/100.-0.30*c.wetness/100.+if rust{0.22}else{0.})}).collect();
 // Conservative local horizon approximation, distance in metres. No claim of ground-truth AO.
 let ao=if flat{vec![255;count]}else{let rad=(n/128).max(1);let dist=c.physical_scale_meters/n as f32*rad as f32;let amp=c.physical_displacement_mm/1000.;(0..count).into_par_iter().map(|i|{let x=i%n;let y=i/n;let center=height[i] as f32;let mut sum=0.;for (dx,dy) in [(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)]{let a=height[at(y as isize+dy*rad as isize,n,c.seamless)*n+at(x as isize+dx*rad as isize,n,c.seamless)] as f32;let distance=dist*if dx!=0&&dy!=0{std::f32::consts::SQRT_2}else{1.};let slope=((a-center)/65535.*amp/distance).max(0.);sum+=slope*slope/(1.+slope*slope);}byte(1.-sum/8.)}).collect()};let normal=normals(&height,n,c,if flat{0.}else{c.physical_displacement_mm});Ok(Self{size:c.resolution,albedo:rgb,normal,roughness,metallic,ao,height})}
 pub fn png(&self,ch:&str)->Result<Vec<u8>,String>{let n=self.size;let img=match ch{"albedo"=>DynamicImage::ImageRgb8(RgbImage::from_raw(n,n,self.albedo.clone()).ok_or("Albedo inválido")?),"normal"=>DynamicImage::ImageRgb8(RgbImage::from_raw(n,n,self.normal.clone()).ok_or("Normal inválida")?),"roughness"|"metallic"|"ao"=>{let a=match ch{"roughness"=>&self.roughness,"metallic"=>&self.metallic,_=>&self.ao};DynamicImage::ImageLuma8(GrayImage::from_raw(n,n,a.clone()).ok_or("Mapa inválido")?)},"height"=>DynamicImage::ImageLuma16(ImageBuffer::<Luma<u16>,Vec<u16>>::from_raw(n,n,self.height.clone()).ok_or("Height inválido")?),_=>return Err("Canal inválido".into())};let mut out=Cursor::new(Vec::new());img.write_to(&mut out,ImageFormat::Png).map_err(|e|e.to_string())?;Ok(out.into_inner())}
 pub fn audit(&self)->Audit{let n=self.size as usize;let k=n*n;let mut channels=BTreeMap::new();for ch in CHANNELS{let values:Vec<f64>=match ch{"albedo"=>self.albedo.chunks_exact(3).map(|p|lum(p) as f64).collect(),"normal"=>self.normal.chunks_exact(3).map(|p|p[1] as f64/255.).collect(),"height"=>self.height.iter().map(|p|*p as f64/65535.).collect(),_=>{let a=match ch{"metallic"=>&self.metallic,"ao"=>&self.ao,_=>&self.roughness};a.iter().map(|v|*v as f64/255.).collect()}};channels.insert(ch.into(),stats(&values,n));}
 let mut tilt=0.;let mut err=0f64;for p in self.normal.chunks_exact(3){let x=2.*p[0] as f64/255.-1.;let y=2.*p[1] as f64/255.-1.;let z=2.*p[2] as f64/255.-1.;let len=(x*x+y*y+z*z).sqrt();tilt+=(z/len).clamp(-1.,1.).acos().to_degrees();err=err.max((len-1.).abs());}
 let a_mean=channels["albedo"].mean;let h_mean=channels["height"].mean;let(mut cov,mut av,mut hv)=(0.,0.,0.);for i in 0..k{let a=lum(&self.albedo[i*3..i*3+3]) as f64-a_mean;let h=self.height[i] as f64/65535.-h_mean;cov+=a*h;av+=a*a;hv+=h*h;}let corr=if channels["albedo"].max>channels["albedo"].min&&channels["height"].max>channels["height"].min&&av>1e-18&&hv>1e-18{Some((cov/(av*hv).sqrt()).clamp(-1.,1.))}else{None};Audit{channels,metallic_zero_pct:100.*self.metallic.iter().filter(|v|**v==0).count() as f64/k as f64,metallic_one_pct:100.*self.metallic.iter().filter(|v|**v==255).count() as f64/k as f64,normal_mean_tilt_deg:tilt/k as f64,normal_max_length_error:err,albedo_height_correlation:corr}}
 pub fn zip(&self,manifest:&serde_json::Value)->Result<Vec<u8>,String>{let mut z=zip::ZipWriter::new(Cursor::new(Vec::new()));let opts=zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);for ch in CHANNELS{z.start_file(format!("{ch}.png"),opts).map_err(|e|e.to_string())?;z.write_all(&self.png(ch)?).map_err(|e|e.to_string())?;}z.start_file("manifest.json",opts).map_err(|e|e.to_string())?;z.write_all(&serde_json::to_vec_pretty(manifest).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;Ok(z.finish().map_err(|e|e.to_string())?.into_inner())}
}
fn stats(v:&[f64],n:usize)->Stats{let mut hist=vec![0u64;256];let(mut min,mut max,mut sum)=(1f64,0f64,0f64);for &x in v{min=min.min(x);max=max.max(x);sum+=x;hist[(x.clamp(0.,1.)*255.).round() as usize]+=1;}let(mut sx,mut sy,mut ix,mut iy)=(0.,0.,0.,0.);for y in 0..n{sx+=(v[y*n]-v[y*n+n-1]).powi(2);sy+=(v[y]-v[(n-1)*n+y]).powi(2);for x in 0..n-1{ix+=(v[y*n+x]-v[y*n+x+1]).powi(2);iy+=(v[x*n+y]-v[(x+1)*n+y]).powi(2);}}Stats{min,max,mean:sum/v.len() as f64,histogram:hist,seam_x_rmse:(sx/n as f64).sqrt(),seam_y_rmse:(sy/n as f64).sqrt(),interior_x_rmse:(ix/(n*(n-1)) as f64).sqrt(),interior_y_rmse:(iy/(n*(n-1)) as f64).sqrt()}}
#[cfg(test)] mod tests{use super::*;fn cfg()->Config{Config{name:"Calibration".into(),category:"aco".into(),resolution:1024,normal_convention:"DirectX".into(),physical_scale_meters:1.,physical_displacement_mm:0.,roughness:5.,wetness:0.,oxidation:0.,wear:0.,micro_detail:0.,delight_intensity:0.,seamless:true,seamless_offset_blend:false,geometry_mode:"flat".into()}}
#[test]fn polished_exact(){let m=Maps::synthetic(&cfg(),"polished_metal").unwrap();assert!(m.albedo.iter().all(|v|*v==230));assert!(m.metallic.iter().all(|v|*v==255));assert!(m.roughness.iter().all(|v|*v==13));assert!(m.ao.iter().all(|v|*v==255));assert!(m.height.iter().all(|v|*v==32768));assert!(m.normal.chunks_exact(3).all(|p|p==[128,128,255]));let png=m.png("height").unwrap();assert_eq!(&png[24..26],&[16,0]);assert!(image::load_from_memory(&png).unwrap().to_luma16().pixels().all(|p|p.0[0]==32768));assert!(m.audit().albedo_height_correlation.is_none());}
#[test]fn flat_pigment_and_mask(){let m=Maps::synthetic(&cfg(),"flat_pigment").unwrap();assert!(m.normal.chunks_exact(3).all(|p|p==[128,128,255]));assert!(m.ao.iter().all(|v|*v==255));let m=Maps::synthetic(&cfg(),"oxidation_mask").unwrap();assert_eq!(m.metallic.iter().filter(|p|**p==0).count(),1024*256);}
#[test]fn directx_flip_and_determinism(){let mut c=cfg();c.physical_displacement_mm=10.;let h:Vec<u16>=(0..64).map(|i|((i/8)*8000)as u16).collect();let dx=normals(&h,8,&c,10.);c.normal_convention="OpenGL".into();let gl=normals(&h,8,&c,10.);for (a,b) in dx.chunks_exact(3).zip(gl.chunks_exact(3)){assert_eq!(a[0],b[0]);assert_eq!(a[2],b[2]);assert!((a[1] as i32+b[1] as i32-255).abs()<=1);}assert_eq!(gl,normals(&h,8,&c,10.));}
#[test]fn invalid_config(){let mut c=cfg();c.category="ferro".into();assert!(c.validate().is_err());c.category="aco".into();c.roughness=f32::NAN;assert!(c.validate().is_err());}
#[test]fn flat_import(){let c=cfg();let m=Maps::synthetic(&c,"flat_pigment").unwrap();let p=m.png("albedo").unwrap();let out=Maps::from_image(&c,&p).unwrap();assert_eq!(out.albedo,m.albedo);assert!(out.height.iter().all(|v|*v==32768));assert!(out.normal.chunks_exact(3).all(|p|p==[128,128,255]));}}
/// Analytic oracles and contract checks added during v0.1 stabilization. Tolerances are derived, not tuned.
#[cfg(test)] mod oracle_tests {
 use super::*;
 fn cfg(res:u32,conv:&str,mm:f32)->Config{Config{name:"Oracle".into(),category:"pedra".into(),resolution:res,normal_convention:conv.into(),physical_scale_meters:1.,physical_displacement_mm:mm,roughness:50.,wetness:0.,oxidation:0.,wear:0.,micro_detail:0.,delight_intensity:0.,seamless:true,seamless_offset_blend:false,geometry_mode:"estimated".into()}}
 fn dec(b:u8)->f64{2.*b as f64/255.-1.}
 // 8-bit rounding (1/255 in [-1,1]) + u16 height quantization through the 2-texel difference + central-difference truncation.
 const NORMAL_TOL:f64=1./255.+2e-4;

 #[test] fn sine_normal_matches_analytic_derivative(){
  for conv in ["OpenGL","DirectX"]{
   let c=cfg(1024,conv,10.);let m=Maps::synthetic(&c,"step_wave_height").unwrap();let n=1024usize;
   let k=std::f64::consts::TAU*4.;let amp=0.010;let mut worst=0f64;
   for y in [0usize,517,1023]{for x in 0..n{
    let slope=0.45*amp*k*(k*x as f64/n as f64).cos();let len=(1.+slope*slope).sqrt();
    let p=&m.normal[(y*n+x)*3..(y*n+x)*3+3];
    worst=worst.max((dec(p[0])-(-slope/len)).abs()).max((dec(p[2])-1./len).abs());
    assert_eq!(p[1],128,"height constant along Y must not tilt Y ({conv})");
   }}
   assert!(worst<=NORMAL_TOL,"{conv}: worst normal error {worst} > {NORMAL_TOL}");
   // The fixture must actually exercise slope: peak tilt is atan(0.45*0.01*8pi) = 6.45 degrees.
   let peak=m.normal.chunks_exact(3).map(|p|dec(p[0]).abs()).fold(0.,f64::max);assert!((peak-0.1124).abs()<0.005,"peak nx {peak}");
  }
 }
 #[test] fn normal_sign_conventions(){
  // Height rising to the right: normal leans left in both conventions. Height rising downward in the image
  // (towards -V): OpenGL green leans up (+), DirectX green is the mirror.
  let n=16usize;let right:Vec<u16>=(0..n*n).map(|i|(20000+(i%n)*1000) as u16).collect();let down:Vec<u16>=(0..n*n).map(|i|(20000+(i/n)*1000) as u16).collect();
  let mut c=cfg(1024,"OpenGL",200.);c.seamless=false;let i=(8*n+8)*3;
  let gl_r=normals(&right,n,&c,200.);let gl_d=normals(&down,n,&c,200.);c.normal_convention="DirectX".into();let dx_r=normals(&right,n,&c,200.);let dx_d=normals(&down,n,&c,200.);
  assert!(gl_r[i]<128&&dx_r[i]<128);assert_eq!(gl_r[i+1],128);assert_eq!(dx_r[i+1],128);
  assert!(gl_d[i+1]>128,"OpenGL +Y");assert!(dx_d[i+1]<128,"DirectX -Y");assert_eq!(gl_d[i],128);assert_eq!(dx_d[i],128);
  assert_eq!(gl_d[i+1] as i32+dx_d[i+1] as i32,255,"conventions are exact mirrors");assert_eq!(gl_r[i],dx_r[i]);
  // Magnitude: slope = (1000/65535)*0.200 m per texel of 1/16 m.
  let s=1000./65535.*0.200*16.;let expect=-s/(1f64+s*s).sqrt();assert!((dec(gl_r[i])-expect).abs()<=NORMAL_TOL);
 }
 #[test] fn physical_slope_is_resolution_independent(){
  let a=Maps::synthetic(&cfg(1024,"OpenGL",10.),"step_wave_height").unwrap();let b=Maps::synthetic(&cfg(2048,"OpenGL",10.),"step_wave_height").unwrap();
  for x in 0..1024usize{for ch in 0..3{let d=(a.normal[x*3+ch] as i32-b.normal[x*2*3+ch] as i32).abs();assert!(d<=1,"x={x} ch={ch} differs by {d}");}}
  assert_eq!(a.height[100],b.height[200]);
 }
 #[test] fn zero_amplitude_gives_flat_normal_even_with_height(){
  let m=Maps::synthetic(&cfg(1024,"DirectX",0.),"step_wave_height").unwrap();assert!(m.normal.chunks_exact(3).all(|p|p==[128,128,255]));assert!(m.height.iter().any(|v|*v!=32768));
 }
 #[test] fn png_contract_all_channels_round_trip(){
  let m=Maps::synthetic(&cfg(1024,"DirectX",10.),"step_wave_height").unwrap();
  for (ch,depth,color) in [("albedo",8u8,2u8),("normal",8,2),("roughness",8,0),("metallic",8,0),("ao",8,0),("height",16,0)]{
   let png=m.png(ch).unwrap();assert_eq!(&png[..8],b"\x89PNG\r\n\x1a\n");assert_eq!(&png[12..16],b"IHDR");
   assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()),1024);assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()),1024);
   assert_eq!((png[24],png[25]),(depth,color),"{ch} IHDR bit depth / colour type");
   let img=image::load_from_memory(&png).unwrap();
   match ch{"albedo"=>assert_eq!(img.to_rgb8().into_raw(),m.albedo),"normal"=>assert_eq!(img.to_rgb8().into_raw(),m.normal),"roughness"=>assert_eq!(img.to_luma8().into_raw(),m.roughness),"metallic"=>assert_eq!(img.to_luma8().into_raw(),m.metallic),"ao"=>assert_eq!(img.to_luma8().into_raw(),m.ao),_=>assert_eq!(img.to_luma16().into_raw(),m.height)}
  }
  assert!(m.png("emissive").is_err());
  // 16-bit precision is real: the fixture holds values that no 8-bit height could represent.
  assert!(m.height.iter().any(|v|*v!=(*v>>8)*257),"height carries no sub-8-bit information");
 }
 #[test] fn zip_lists_six_maps_and_manifest(){
  let m=Maps::synthetic(&cfg(1024,"DirectX",0.),"polished_metal").unwrap();let bytes=m.zip(&serde_json::json!({"k":1})).unwrap();
  let mut z=zip::ZipArchive::new(Cursor::new(bytes)).unwrap();let names:Vec<String>=(0..z.len()).map(|i|z.by_index(i).unwrap().name().to_string()).collect();
  assert_eq!(names,["albedo.png","normal.png","roughness.png","metallic.png","ao.png","height.png","manifest.json"]);
  let mut h=Vec::new();std::io::Read::read_to_end(&mut z.by_name("height.png").unwrap(),&mut h).unwrap();assert_eq!(h,m.png("height").unwrap());
 }
 #[test] fn box_blur_preserves_constants_and_periodic_mean(){
  let n=64usize;assert!(blur(&vec![0.37f32;n*n],n,5,true).iter().all(|v|(*v-0.37).abs()<1e-6));assert!(blur(&vec![0.37f32;n*n],n,5,false).iter().all(|v|(*v-0.37).abs()<1e-6));
  let src:Vec<f32>=(0..n*n).map(|i|((i*2654435761usize)%1000) as f32/1000.).collect();let out=blur(&src,n,3,true);
  let mean=|v:&[f32]|v.iter().map(|x|*x as f64).sum::<f64>()/v.len() as f64;assert!((mean(&src)-mean(&out)).abs()<1e-6);
  // Direct O(r^2) reference at a few texels, including wrapped corners.
  for (x,y) in [(0usize,0usize),(63,63),(10,40),(0,31)]{let mut s=0f64;for dy in -3isize..=3{for dx in -3isize..=3{s+=src[at(y as isize+dy,n,true)*n+at(x as isize+dx,n,true)] as f64;}}assert!((out[y*n+x] as f64-s/49.).abs()<1e-5,"({x},{y})");}
 }
 #[test] fn estimated_import_is_deterministic_bounded_and_not_stretched(){
  let mut c=cfg(1024,"OpenGL",2.);c.micro_detail=50.;let src=Maps::synthetic(&cfg(1024,"OpenGL",0.),"periodic_grid").unwrap().png("albedo").unwrap();
  let a=Maps::from_image(&c,&src).unwrap();let b=Maps::from_image(&c,&src).unwrap();
  assert_eq!(a.height,b.height);assert_eq!(a.normal,b.normal);assert_eq!(a.ao,b.ao);assert_eq!(a.albedo,b.albedo);assert_eq!(a.roughness,b.roughness);assert_eq!(a.metallic,b.metallic);
  let (lo,hi)=(*a.height.iter().min().unwrap(),*a.height.iter().max().unwrap());assert!(lo<hi,"estimated mode must produce relief for a contrast pattern");
  assert!(lo>0&&hi<65535,"height must not be auto-stretched or clipped: {lo}..{hi}");
  let audit=a.audit();assert!(audit.normal_max_length_error<0.01,"normal length error {}",audit.normal_max_length_error);
  assert_eq!(audit.metallic_zero_pct,100.);assert!(a.roughness.iter().all(|v|*v==128));
 }
 #[test] fn import_rejects_non_square_and_garbage(){
  let c=cfg(1024,"OpenGL",0.);let mut out=Cursor::new(Vec::new());DynamicImage::ImageRgb8(RgbImage::new(8,4)).write_to(&mut out,ImageFormat::Png).unwrap();
  assert!(Maps::from_image(&c,&out.into_inner()).is_err());assert!(Maps::from_image(&c,b"not an image").is_err());assert!(Maps::from_image(&c,&[]).is_err());
 }
 #[test] fn oxidation_fixture_is_three_quarters_metal(){
  let mut c=cfg(1024,"DirectX",0.);c.category="aco".into();let a=Maps::synthetic(&c,"oxidation_mask").unwrap().audit();
  assert_eq!(a.metallic_one_pct,75.);assert_eq!(a.metallic_zero_pct,25.);
 }
}
