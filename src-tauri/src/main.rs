#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use agi_material_core::{Config,Maps,CHANNELS,VERSION};
use base64::{engine::general_purpose::STANDARD,Engine as _};
use serde::Serialize;
use serde_json::{json,Value};
use std::{collections::BTreeMap,sync::{atomic::{AtomicBool,Ordering},Arc,Mutex},time::Duration};
use tauri::State;
struct Active {maps:Maps,manifest:Value,source:Option<Vec<u8>>}
const MODELS:[&str;4]=["gemini-nano-banana-2.1","gemini-3.1-flash-image","gemini-3.1-flash-lite-image","gemini-3-pro-image"];
const NO_KEY:&str="Configure GEMINI_API_KEY ou a chave da sessão";
const MAX_RESPONSE_BYTES:usize=160*1024*1024;
#[derive(Default)] struct Studio {key:Mutex<Option<String>>,active:Mutex<Option<Arc<Active>>>,ai_in_flight:AtomicBool}
/// Clears the in-flight flag on every exit path of a paid request, including errors.
struct FlightGuard<'a>(&'a AtomicBool);
impl Drop for FlightGuard<'_>{fn drop(&mut self){self.0.store(false,Ordering::SeqCst)}}
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct ResultView {maps:BTreeMap<String,String>,height_samples:String,preview_size:u32,manifest:Value}
fn lock<T>(m:&Mutex<T>)->Result<std::sync::MutexGuard<'_,T>,String>{m.lock().map_err(|_|"Estado local indisponível".into())}
/// Header-safe key: visible ASCII only, bounded length. Errors never echo the value.
fn normalize_key(raw:&str)->Result<Option<String>,String>{let key=raw.trim();if key.is_empty(){return Ok(None)}if key.len()>512||!key.bytes().all(|b|b.is_ascii_graphic()){return Err("Formato de chave inválido".into())}Ok(Some(key.into()))}
fn env_key()->Result<Option<String>,String>{match std::env::var("GEMINI_API_KEY"){Ok(v)=>normalize_key(&v).map_err(|_|"GEMINI_API_KEY do ambiente tem formato inválido".to_string()),Err(_)=>Ok(None)}}
/// Session key wins; the environment variable is only a fallback.
fn resolve_key(s:&Studio)->Result<String,String>{if let Some(k)=lock(&s.key)?.clone(){return Ok(k)}env_key()?.ok_or_else(||NO_KEY.to_string())}
#[tauri::command] fn set_api_key(key:String,s:State<'_,Studio>)->Result<(),String>{*lock(&s.key)?=normalize_key(&key)?;Ok(())}
#[tauri::command] fn has_api_key(s:State<'_,Studio>)->Result<bool,String>{Ok(lock(&s.key)?.is_some()||matches!(env_key(),Ok(Some(_))))}
fn image_data(v:&Value)->Option<&str>{if let Some(o)=v.as_object(){if o.get("thought").and_then(Value::as_bool)==Some(true)||o.get("type").and_then(Value::as_str).map(|t|t.contains("thought")).unwrap_or(false){return None;}if o.get("type").and_then(Value::as_str)==Some("image"){if let Some(d)=o.get("data").and_then(Value::as_str){return Some(d)}}for k in ["output_image","outputs","content","steps","parts","output"]{if let Some(d)=o.get(k).and_then(image_data){return Some(d)}}}else if let Some(a)=v.as_array(){return a.iter().find_map(image_data)}None}
fn validate_ai(model:&str,prompt:&str)->Result<(),String>{
 if !MODELS.contains(&model){return Err("Modelo não autorizado".into())}
 if prompt.trim().is_empty()||prompt.len()>20000{return Err("Prompt vazio ou demasiado longo".into())}
 Ok(())
}
fn request_body(model:&str,prompt:&str,res:u32)->Value{json!({"model":model,"input":prompt,"response_format":{"type":"image","aspect_ratio":"1:1","image_size":format!("{}K",res/1024)}})}
/// Short diagnostic from the provider error body. Redacts the key defensively and strips control characters.
fn api_error(status:u16,body:&[u8],key:&str)->String{
 let detail=serde_json::from_slice::<Value>(body).ok().and_then(|v|{let e=v.get("error")?;Some(format!("{} {}",e.get("status").and_then(Value::as_str).unwrap_or(""),e.get("message").and_then(Value::as_str).unwrap_or("")))}).unwrap_or_default();
 let detail:String=detail.replace(key,"[chave removida]").chars().filter(|c|!c.is_control()).take(300).collect();
 let detail=detail.trim();
 format!("Gemini HTTP {status}{}{detail}. Confira chave, faturamento, disponibilidade, cota ou política. Não houve retry automático.",if detail.is_empty(){""}else{": "})
}
async fn read_capped(mut r:reqwest::Response,max:usize)->Result<Vec<u8>,String>{
 const TOO_BIG:&str="Resposta Gemini excede o limite local; o pedido pode ter sido cobrado. Não houve retry automático.";
 if r.content_length().map(|n|n>max as u64).unwrap_or(false){return Err(TOO_BIG.into())}
 let mut out=Vec::new();
 while let Some(c)=r.chunk().await.map_err(|_|"Falha ao ler a resposta Gemini; o pedido pode ter sido cobrado. Não houve retry automático.")?{if out.len()+c.len()>max{return Err(TOO_BIG.into())}out.extend_from_slice(&c);}
 Ok(out)
}
/// One HTTPS request, no retry, no redirect, no fallback model. Never called by procedural/import/reprocess.
async fn nano(key:String,model:String,prompt:String,res:u32)->Result<Vec<u8>,String>{
 validate_ai(&model,&prompt)?;
 let mut auth=reqwest::header::HeaderValue::from_str(&key).map_err(|_|"Formato de chave inválido")?;auth.set_sensitive(true);
 let client=reqwest::Client::builder().https_only(true).timeout(Duration::from_secs(240)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_|"Não foi possível iniciar cliente HTTPS")?;
 let response=client.post("https://generativelanguage.googleapis.com/v1beta/interactions").header("x-goog-api-key",auth).header("Api-Revision","2026-05-20").json(&request_body(&model,&prompt,res)).send().await.map_err(|_|"Falha de rede ou timeout; se o pedido chegou ao Gemini, pode ter sido cobrado. Não houve retry automático.")?;
 let status=response.status();
 if !status.is_success(){let body=read_capped(response,64*1024).await.unwrap_or_default();return Err(api_error(status.as_u16(),&body,&key))}
 let raw=read_capped(response,MAX_RESPONSE_BYTES).await?;
 let body:Value=serde_json::from_slice(&raw).map_err(|_|"Resposta Gemini não é JSON válido; o pedido pode ter sido cobrado.")?;
 let data=image_data(&body).ok_or("Gemini não devolveu uma imagem final (possível bloqueio ou resposta incompleta).")?;
 if data.len()>140_000_000{return Err("Imagem excede limite local".into())}
 STANDARD.decode(data).map_err(|_|"Imagem Gemini inválida".into())
}
fn prepare(c:Config,mode:String,synthetic:String,source:Option<Vec<u8>>,prompt:String,model:String,preset:Value)->Result<(Active,ResultView),String>{let maps=if mode=="procedural"{Maps::synthetic(&c,&synthetic)?}else{Maps::from_image(&c,source.as_deref().ok_or("Importe um albedo primeiro")?)?};let actual_mm=if (mode=="procedural"&&synthetic!="step_wave_height"&&synthetic!="sine_wave")||c.geometry_mode=="flat"&&mode!="procedural"{0.}else{c.physical_displacement_mm};let audit=maps.audit();let manifest=json!({"algorithmVersion":VERSION,"name":c.name,"source":mode,"syntheticMaterial":if mode=="procedural"{Some(synthetic)}else{None},"model":if mode=="ai"{Some(model)}else{None},"promptFinal":if mode=="ai"{Some(prompt)}else{None},"resolution":maps.size,"physicalScaleMeters":c.physical_scale_meters,"physicalDisplacementMm":actual_mm,"heightReference":0.5,"normalConvention":c.normal_convention,"preset":preset,"coreConfig":c,"maps":{"albedo":{"file":"albedo.png","encoding":"sRGB RGB8"},"normal":{"file":"normal.png","encoding":"linear RGB8"},"roughness":{"file":"roughness.png","encoding":"linear gray8"},"metallic":{"file":"metallic.png","encoding":"linear gray8"},"ao":{"file":"ao.png","encoding":"linear gray8"},"height":{"file":"height.png","encoding":"linear gray16"}},"audit":audit,"geometryConfidence":if mode=="procedural"{"analytic fixture"}else{"heuristic estimate; not measured geometry"}});
 // IPC transfers full PNGs in v0.1; direct 16-bit height preview samples are capped at 512².
 let mut urls=BTreeMap::new();for ch in CHANNELS{urls.insert(ch.into(),format!("data:image/png;base64,{}",STANDARD.encode(maps.png(ch)?)));}let p=maps.size.min(512);let mut h=Vec::with_capacity((p*p*2)as usize);for y in 0..p{for x in 0..p{let i=((y*maps.size/p)*maps.size+x*maps.size/p)as usize;h.extend_from_slice(&maps.height[i].to_le_bytes());}}let view=ResultView{maps:urls,height_samples:STANDARD.encode(h),preview_size:p,manifest:manifest.clone()};Ok((Active{maps,manifest,source},view))}
#[allow(clippy::too_many_arguments)]
#[tauri::command] async fn generate(config:Config,mode:String,synthetic:String,source_base64:Option<String>,prompt:String,model:String,preset:Value,cost_confirmed:bool,s:State<'_,Studio>)->Result<ResultView,String>{config.validate()?;if !["procedural","import","ai","reprocess"].contains(&mode.as_str()){return Err("Origem inválida".into())}if !preset.is_object()||serde_json::to_vec(&preset).map(|v|v.len()>256*1024).unwrap_or(true){return Err("Preset inválido ou demasiado grande".into())}let (bytes,actual_mode,actual_prompt,actual_model)=match mode.as_str(){"procedural"=>(None,mode,prompt,model),"ai"=>{
  // Paid path: explicit confirmation flag, local validation before any network use, one request at a time.
  if !cost_confirmed{return Err("Pedido Gemini não confirmado: a confirmação de custo é obrigatória".into())}
  validate_ai(&model,&prompt)?;let key=resolve_key(&s)?;
  if s.ai_in_flight.swap(true,Ordering::SeqCst){return Err("Já existe um pedido Gemini em andamento; aguarde o resultado".into())}
  let _flight=FlightGuard(&s.ai_in_flight);
  let b=nano(key,model.clone(),prompt.clone(),config.resolution).await?;(Some(b),mode,prompt,model)},"import"=>{let data=source_base64.ok_or("Selecione um arquivo")?;if data.len()>140_000_000{return Err("Arquivo excede limite".into())}(Some(STANDARD.decode(data).map_err(|_|"Base64 inválido")?),mode,prompt,model)},_=>{let active=lock(&s.active)?.clone().ok_or("Nenhum albedo ativo")?;let b=active.source.clone().ok_or("O material sintético não tem albedo de origem; gere o teste novamente")?;(Some(b),active.manifest["source"].as_str().unwrap_or("import").into(),active.manifest["promptFinal"].as_str().unwrap_or("").into(),active.manifest["model"].as_str().unwrap_or("").into())}};
 let (active,view)=tauri::async_runtime::spawn_blocking(move||prepare(config,actual_mode,synthetic,bytes,actual_prompt,actual_model,preset)).await.map_err(|_|"Tarefa de processamento interrompida")??;*lock(&s.active)?=Some(Arc::new(active));Ok(view)}
#[tauri::command] async fn export_package(path:String,s:State<'_,Studio>)->Result<(),String>{let active=lock(&s.active)?.clone().ok_or("Nenhum material ativo")?;let path=std::path::PathBuf::from(path);if !path.is_absolute(){return Err("Caminho de exportação inválido".into())}if path.extension().and_then(|s|s.to_str()).map(|s|s.eq_ignore_ascii_case("zip"))!=Some(true){return Err("Selecione um caminho .zip".into()) }tauri::async_runtime::spawn_blocking(move||{let data=active.maps.zip(&active.manifest)?;std::fs::write(path,data).map_err(|e|e.to_string())}).await.map_err(|_|"Exportação interrompida")?}
fn main(){tauri::Builder::default().plugin(tauri_plugin_dialog::init()).manage(Studio::default()).invoke_handler(tauri::generate_handler![set_api_key,has_api_key,generate,export_package]).run(tauri::generate_context!()).expect("Falha ao iniciar AGI Material Studio");}
#[cfg(test)]mod tests{use super::*;
fn cfg_json()->Value{json!({"name":"T","category":"aco","resolution":1024,"normalConvention":"DirectX","physicalScaleMeters":1.0,"physicalDisplacementMm":0.0,"roughness":5.0,"wetness":0.0,"oxidation":0.0,"wear":0.0,"microDetail":0.0,"delightIntensity":0.0,"seamless":true,"seamlessOffsetBlend":false,"geometryMode":"flat"})}
#[test]fn output_parser(){let v=json!({"steps":[{"type":"thought","content":[{"type":"image","data":"ignore"}]},{"type":"model_output","content":[{"type":"image","data":"final"}]}]});assert_eq!(image_data(&v),Some("final"));}
#[test]fn output_parser_rejects_thought_only_and_text(){
 assert_eq!(image_data(&json!({"steps":[{"type":"thought","content":[{"type":"image","data":"x"}]}]})),None);
 assert_eq!(image_data(&json!({"steps":[{"type":"model_output","content":[{"type":"text","text":"sem imagem"}]}]})),None);
 assert_eq!(image_data(&json!({"steps":[{"thought":true,"type":"model_output","content":[{"type":"image","data":"x"}]}]})),None);
}
#[test]fn key_format(){
 assert_eq!(normalize_key("  ").unwrap(),None);
 assert_eq!(normalize_key(" abc-DEF_123 \n").unwrap().as_deref(),Some("abc-DEF_123"));
 for bad in ["a b","a\tb","chave\u{e9}","a\u{0}b","a\r\nX-Evil: 1"]{assert!(normalize_key(bad).is_err());}
 assert!(normalize_key(&"k".repeat(513)).is_err());assert!(normalize_key(&"k".repeat(512)).unwrap().is_some());
}
#[test]fn key_error_does_not_echo_value(){let e=normalize_key("segredo com espaço").unwrap_err();assert!(!e.contains("segredo"));}
#[test]fn request_contract(){
 let b=request_body("gemini-nano-banana-2.1","p",2048);
 assert_eq!(b,json!({"model":"gemini-nano-banana-2.1","input":"p","response_format":{"type":"image","aspect_ratio":"1:1","image_size":"2K"}}));
 assert!(b.get("tools").is_none());
 assert_eq!(request_body("m","p",1024)["response_format"]["image_size"],"1K");assert_eq!(request_body("m","p",4096)["response_format"]["image_size"],"4K");
}
#[test]fn ai_validation_is_local(){
 assert!(validate_ai("gemini-nano-banana-2.1","ok").is_ok());assert!(validate_ai("gemini-outro","ok").is_err());
 assert!(validate_ai("gemini-nano-banana-2.1","  ").is_err());assert!(validate_ai("gemini-nano-banana-2.1",&"x".repeat(20001)).is_err());
}
#[test]fn api_error_is_sanitized(){
 let body=br#"{"error":{"code":400,"status":"INVALID_ARGUMENT","message":"API key SEGREDO123 not valid.\nline2"}}"#;
 let e=api_error(400,body,"SEGREDO123");
 assert!(e.contains("Gemini HTTP 400: INVALID_ARGUMENT"));assert!(!e.contains("SEGREDO123"));assert!(!e.contains('\n'));assert!(e.contains("Não houve retry automático"));
 assert!(api_error(503,b"<html>","k").starts_with("Gemini HTTP 503. "));
 let long=format!(r#"{{"error":{{"message":"{}"}}}}"#,"a".repeat(5000));assert!(api_error(500,long.as_bytes(),"k").len()<600);
}
#[test]fn flight_guard_releases(){let f=AtomicBool::new(false);{assert!(!f.swap(true,Ordering::SeqCst));let _g=FlightGuard(&f);assert!(f.swap(true,Ordering::SeqCst));}assert!(!f.load(Ordering::SeqCst));}
#[test]fn manifest_never_contains_credentials(){
 let c:Config=serde_json::from_value(cfg_json()).unwrap();
 let (active,view)=prepare(c,"procedural".into(),"polished_metal".into(),None,String::new(),String::new(),json!({"schemaVersion":"1.0"})).unwrap();
 let text=serde_json::to_string(&active.manifest).unwrap().to_lowercase();
 for needle in ["apikey","api_key","x-goog"]{assert!(!text.contains(needle));}
 assert_eq!(view.maps.len(),6);assert_eq!(view.preview_size,512);assert_eq!(active.manifest["physicalDisplacementMm"],0.0);assert!(active.manifest["model"].is_null());assert!(active.manifest["promptFinal"].is_null());assert!(active.source.is_none());
}
#[test]fn config_contract_rejects_unknown_fields(){let mut v=cfg_json();assert!(serde_json::from_value::<Config>(v.clone()).is_ok());v["apiKey"]=json!("x");assert!(serde_json::from_value::<Config>(v).is_err());}}
