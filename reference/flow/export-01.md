### Arquivos de Configuração e Tipos (`types.ts` & `metadata.json`)

#### `/workspace/metadata.json`

```
{"name":"AGI Material Studio","description":"Estúdio profissional de materiais PBR e mapas de textura AAA para RPG medieval nórdico"}

```

#### `/workspace/types.ts`

```
export type MaterialCategory =
  | 'madeira'
  | 'granito'
  | 'pedra'
  | 'ferro_forjado'
  | 'aco'
  | 'couro'
  | 'tecido'
  | 'neve'
  | 'gelo'
  | 'terra'
  | 'lama'
  | 'musgo'
  | 'pele_humana'
  | string;

export type PBRResolution = 1024 | 2048 | 4096;
export type NormalConvention = 'opengl' | 'directx';

export interface MaterialParameters {
  name?: string;
  category: MaterialCategory;
  description: string;
  aging: number;
  wear: number;
  roughness: number;
  wetness: number;
  dirt: number;
  oxidation: number;
  imperfections: number;
  detailScale: number;
  chromaticVar: number;
  microDetail: number;
  seamless: boolean;
  seamlessOffsetBlend: boolean;
  resolution: PBRResolution;
  delightIntensity: number;
  physicalScaleMeters: number;
  heightReliefIntensity: number;
  normalConvention: NormalConvention;
  prompt?: string;
  referenceImage?: {
    mediaId: string;
    base64: string;
  };
}

export interface RendererState {
  geometry: Geometry3D;
  environment: string;
  exposure: number;
  azimuth: number;
  elevation: number;
  lightIntensity: number;
  uvScale: number;
  normalIntensity: number;
  autoRotate: boolean;
  toggles: PBRChannelToggles;
}

export interface MaterialStudioPresetJSON {
  schemaVersion: string;
  name: string;
  category: string;
  description?: string;
  prompt?: string;
  resolution: PBRResolution;
  normalConvention: 'DirectX' | 'OpenGL' | NormalConvention;
  deLighting?: number;
  delightIntensity?: number;
  physicalScaleMeters: number;
  physicalDisplacementMm?: number;
  heightReliefIntensity?: number;
  seamless: boolean;
  seamlessOffsetBlend?: boolean;
  aging: number;
  wear: number;
  roughness: number;
  wetness: number;
  dirt: number;
  oxidation: number;
  imperfections: number;
  colorVariation?: number;
  chromaticVar?: number;
  microDetail: number;
  detailScale: number;
  renderer?: {
    geometry?: Geometry3D;
    environment?: string;
    exposure?: number;
    azimuth?: number;
    elevation?: number;
    lightIntensity?: number;
    uvScale?: number;
    normalIntensity?: number;
    autoRotate?: boolean;
    toggles?: Partial<PBRChannelToggles>;
  };
}

export interface PBRChannelToggles {
  useAlbedo: boolean;
  useNormal: boolean;
  useRoughness: boolean;
  useMetallic: boolean;
  useAO: boolean;
  useHeight: boolean;
}

export interface ChannelHistograms {
  albedo: number[];
  normal: number[];
  roughness: number[];
  metallic: number[];
  ao: number[];
  height: number[];
}

export interface QualityAudit {
  resolutionWidth: number;
  resolutionHeight: number;
  bitDepth: string;
  colorSpaceAlbedo: string;
  colorSpaceData: string;
  normalConvention: NormalConvention;
  albedoHeightCorrelation: number;
  normalMeanTiltAngle: number;
  normalNormalizationError: number;
  seamHorizontalDiscontinuityRMSE: number;
  seamVerticalDiscontinuityRMSE: number;
  seamlessScore: number;
  metallicValidationPass: boolean;
  metallicDielectricRatio: number;
  histograms: ChannelHistograms;
}

export interface PBRMaps {
  albedo: string;
  albedoRaw?: string;
  normal: string;
  roughness: string;
  metallic: string;
  ao: string;
  height: string;
  height16bit?: string;
  height16bitGrayscale?: string;
  height16bitRGPacked?: string;
  physicalDisplacementMm?: number;
  seamlessScore: number;
  delighted: boolean;
  audit: QualityAudit;
}

export interface MaterialPreset {
  id: MaterialCategory;
  name: string;
  nordicTitle: string;
  iconName: string;
  params: MaterialParameters;
  promptHint: string;
}

export interface CustomPreset {
  id: string;
  name: string;
  createdAt: number;
  json: MaterialStudioPresetJSON;
}

export interface MaterialVersion {
  id: string;
  timestamp: number;
  name: string;
  params: MaterialParameters;
  maps: PBRMaps;
  mediaId?: string;
}

export type ViewMode = 'maps' | '3d_preview' | 'tiling_3x3' | 'inspector' | 'compare';
export type Geometry3D = 'sphere' | 'plane' | 'cube' | 'shader_ball';

export interface LightingEnvironment {
  id: string;
  name: string;
  lightColor: string;
  ambientColor: string;
  intensity: number;
  azimuth: number;
  elevation: number;
  skyColor?: string;
  groundColor?: string;
}

export type SyntheticTestMaterialId =
  | 'flat_dielectric'
  | 'polished_metal'
  | 'roughness_steps'
  | 'flat_normal'
  | 'step_wave_height'
  | 'periodic_grid';

export interface SyntheticTestMaterial {
  id: SyntheticTestMaterialId;
  name: string;
  description: string;
  params: MaterialParameters;
}

```

---

### Módulos de Serviço (`/workspace/services/`)

#### `/workspace/services/png16bitEncoder.ts`

```
const crcTable = new Uint32Array(256);
for (let n = 0; n < 256; n++) {
  let c = n;
  for (let k = 0; k < 8; k++) {
    if (c & 1) {
      c = 0xedb88320 ^ (c >>> 1);
    } else {
      c = c >>> 1;
    }
  }
  crcTable[n] = c >>> 0;
}

function updateCrc(crc: number, buf: Uint8Array): number {
  let c = crc;
  for (let i = 0; i < buf.length; i++) {
    c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  }
  return c;
}

function crc32(buf: Uint8Array): number {
  return (updateCrc(0xffffffff, buf) ^ 0xffffffff) >>> 0;
}

function adler32(buf: Uint8Array): number {
  let s1 = 1;
  let s2 = 0;
  for (let i = 0; i < buf.length; i++) {
    s1 = (s1 + buf[i]) % 65521;
    s2 = (s2 + s1) % 65521;
  }
  return ((s2 << 16) | s1) >>> 0;
}

export function createTrue16BitGrayscalePngBase64(
  heightBufferFloat: Float32Array,
  width: number,
  height: number
): string {
  const bytesPerPixel = 2;
  const scanlineLength = 1 + width * bytesPerPixel;
  const rawData = new Uint8Array(height * scanlineLength);

  let rawOffset = 0;
  let floatIdx = 0;

  for (let y = 0; y < height; y++) {
    rawData[rawOffset++] = 0;
    for (let x = 0; x < width; x++) {
      const valFloat = heightBufferFloat[floatIdx++];
      const val16 = Math.min(65535, Math.max(0, Math.round(valFloat * 65535.0)));
      rawData[rawOffset++] = (val16 >> 8) & 0xff;
      rawData[rawOffset++] = val16 & 0xff;
    }
  }

  const zlibHeader = new Uint8Array([0x78, 0x01]);
  const adler = adler32(rawData);
  const adlerBytes = new Uint8Array([
    (adler >>> 24) & 0xff,
    (adler >>> 16) & 0xff,
    (adler >>> 8) & 0xff,
    adler & 0xff,
  ]);

  const maxBlockSize = 65535;
  const numBlocks = Math.ceil(rawData.length / maxBlockSize);
  const deflateHeaderLength = numBlocks * 5;
  const zlibDataLength = zlibHeader.length + deflateHeaderLength + rawData.length + adlerBytes.length;
  const zlibStream = new Uint8Array(zlibDataLength);

  zlibStream.set(zlibHeader, 0);
  let zlibOffset = zlibHeader.length;
  let srcOffset = 0;

  for (let b = 0; b < numBlocks; b++) {
    const isLast = b === numBlocks - 1 ? 1 : 0;
    const blockLen = Math.min(maxBlockSize, rawData.length - srcOffset);
    const nlen = blockLen ^ 0xffff;

    zlibStream[zlibOffset++] = isLast;
    zlibStream[zlibOffset++] = blockLen & 0xff;
    zlibStream[zlibOffset++] = (blockLen >> 8) & 0xff;
    zlibStream[zlibOffset++] = nlen & 0xff;
    zlibStream[zlibOffset++] = (nlen >> 8) & 0xff;

    zlibStream.set(rawData.subarray(srcOffset, srcOffset + blockLen), zlibOffset);
    zlibOffset += blockLen;
    srcOffset += blockLen;
  }
  zlibStream.set(adlerBytes, zlibOffset);

  const createChunk = (typeStr: string, data: Uint8Array): Uint8Array => {
    const typeBytes = new Uint8Array([
      typeStr.charCodeAt(0),
      typeStr.charCodeAt(1),
      typeStr.charCodeAt(2),
      typeStr.charCodeAt(3),
    ]);
    const chunkLength = data.length;
    const result = new Uint8Array(4 + 4 + chunkLength + 4);

    result[0] = (chunkLength >>> 24) & 0xff;
    result[1] = (chunkLength >>> 16) & 0xff;
    result[2] = (chunkLength >>> 8) & 0xff;
    result[3] = chunkLength & 0xff;

    result.set(typeBytes, 4);
    result.set(data, 8);

    const crcBuf = new Uint8Array(4 + chunkLength);
    crcBuf.set(typeBytes, 0);
    crcBuf.set(data, 4);
    const crcVal = crc32(crcBuf);

    const crcOffset = 8 + chunkLength;
    result[crcOffset] = (crcVal >>> 24) & 0xff;
    result[crcOffset + 1] = (crcVal >>> 16) & 0xff;
    result[crcOffset + 2] = (crcVal >>> 8) & 0xff;
    result[crcOffset + 3] = crcVal & 0xff;

    return result;
  };

  const pngSignature = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]);

  const ihdrData = new Uint8Array(13);
  ihdrData[0] = (width >>> 24) & 0xff;
  ihdrData[1] = (width >>> 16) & 0xff;
  ihdrData[2] = (width >>> 8) & 0xff;
  ihdrData[3] = width & 0xff;

  ihdrData[4] = (height >>> 24) & 0xff;
  ihdrData[5] = (height >>> 16) & 0xff;
  ihdrData[6] = (height >>> 8) & 0xff;
  ihdrData[7] = height & 0xff;

  ihdrData[8] = 16;
  ihdrData[9] = 0;
  ihdrData[10] = 0;
  ihdrData[11] = 0;
  ihdrData[12] = 0;

  const ihdrChunk = createChunk('IHDR', ihdrData);
  const idatChunk = createChunk('IDAT', zlibStream);
  const iendChunk = createChunk('IEND', new Uint8Array(0));

  const totalPngLength = pngSignature.length + ihdrChunk.length + idatChunk.length + iendChunk.length;
  const pngBinary = new Uint8Array(totalPngLength);

  let offset = 0;
  pngBinary.set(pngSignature, offset); offset += pngSignature.length;
  pngBinary.set(ihdrChunk, offset);    offset += ihdrChunk.length;
  pngBinary.set(idatChunk, offset);    offset += idatChunk.length;
  pngBinary.set(iendChunk, offset);    offset += iendChunk.length;

  let binaryStr = '';
  const chunkSize = 8192;
  for (let i = 0; i < pngBinary.length; i += chunkSize) {
    const sub = pngBinary.subarray(i, Math.min(i + chunkSize, pngBinary.length));
    binaryStr += String.fromCharCode.apply(null, sub as any);
  }

  const base64Str = btoa(binaryStr);
  return `data:image/png;base64,${base64Str}`;
}

export function encodeRGPacked16BitHeightDataUrl(heightBufferFloat: Float32Array, width: number, height: number): string {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d')!;
  const imgData = ctx.createImageData(width, height);
  const p = imgData.data;

  for (let i = 0; i < heightBufferFloat.length; i++) {
    const val16 = Math.min(65535, Math.max(0, Math.round(heightBufferFloat[i] * 65535.0)));
    const highByte = (val16 >> 8) & 0xff;
    const lowByte = val16 & 0xff;

    const pIdx = i * 4;
    p[pIdx] = highByte;
    p[pIdx + 1] = lowByte;
    p[pIdx + 2] = 0;
    p[pIdx + 3] = 255;
  }

  ctx.putImageData(imgData, 0, 0);
  return canvas.toDataURL('image/png');
}

```

#### `/workspace/services/presetManager.ts`

```
import { MaterialParameters, RendererState, MaterialStudioPresetJSON, PBRResolution, NormalConvention, MaterialCategory } from '../types';

export const SCHEMA_VERSION = '1.0';

export const EXAMPLE_PRESET_JSON: MaterialStudioPresetJSON = {
  schemaVersion: '1.0',
  name: 'Medieval Nordic Ashlar',
  category: 'stone',
  description: 'Granito cinza talhado à mão com argamassa rebaixada e pátina de líquen nórdico.',
  prompt: 'Pedra de cantaria medieval nórdica, granito cinza talhado à mão, argamassa rebaixada, desgaste natural e microdetalhes minerais.',
  resolution: 2048,
  normalConvention: 'DirectX',
  deLighting: 30,
  physicalScaleMeters: 2.0,
  physicalDisplacementMm: 20,
  seamless: true,
  seamlessOffsetBlend: true,
  aging: 65,
  wear: 45,
  roughness: 85,
  wetness: 0,
  dirt: 15,
  oxidation: 0,
  imperfections: 45,
  colorVariation: 30,
  microDetail: 65,
  detailScale: 1.0,
  renderer: {
    geometry: 'sphere',
    environment: 'neutral_studio',
    exposure: 1.5,
    azimuth: 45,
    elevation: 45,
    lightIntensity: 1.2,
    uvScale: 1.0,
    normalIntensity: 0.6,
    autoRotate: false,
    toggles: {
      useAlbedo: true,
      useNormal: true,
      useRoughness: true,
      useMetallic: true,
      useAO: true,
      useHeight: true,
    },
  },
};

export function exportPresetToJSON(
  params: MaterialParameters,
  renderer: RendererState,
  presetName?: string
): MaterialStudioPresetJSON {
  const normConv = params.normalConvention === 'directx' ? 'DirectX' : 'OpenGL';
  const displacementMm = Math.round((params.physicalScaleMeters || 2.0) * (params.heightReliefIntensity / 100.0) * 25.0);

  return {
    schemaVersion: SCHEMA_VERSION,
    name: presetName || params.name || 'Custom Material Preset',
    category: params.category,
    description: params.description,
    prompt: params.prompt || `Superfície de ${params.category}, ${params.description}`,
    resolution: params.resolution,
    normalConvention: normConv,
    deLighting: params.delightIntensity,
    delightIntensity: params.delightIntensity,
    physicalScaleMeters: params.physicalScaleMeters,
    physicalDisplacementMm: displacementMm,
    heightReliefIntensity: params.heightReliefIntensity,
    seamless: params.seamless,
    seamlessOffsetBlend: params.seamlessOffsetBlend,
    aging: params.aging,
    wear: params.wear,
    roughness: params.roughness,
    wetness: params.wetness,
    dirt: params.dirt,
    oxidation: params.oxidation,
    imperfections: params.imperfections,
    colorVariation: params.chromaticVar,
    chromaticVar: params.chromaticVar,
    microDetail: params.microDetail,
    detailScale: params.detailScale,
    renderer: {
      geometry: renderer.geometry,
      environment: renderer.environment,
      exposure: renderer.exposure,
      azimuth: renderer.azimuth,
      elevation: renderer.elevation,
      lightIntensity: renderer.lightIntensity,
      uvScale: renderer.uvScale,
      normalIntensity: renderer.normalIntensity,
      autoRotate: renderer.autoRotate,
      toggles: { ...renderer.toggles },
    },
  };
}

export interface ValidationResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
  parsedParams?: MaterialParameters;
  parsedRenderer?: Partial<RendererState>;
}

export function validateAndParsePresetJSON(rawText: string): ValidationResult {
  const errors: string[] = [];
  const warnings: string[] = [];

  let obj: any;
  try {
    obj = JSON.parse(rawText);
  } catch (err: any) {
    return {
      valid: false,
      errors: [`JSON Inválido: ${err.message || 'Erro de sintaxe JSON'}`],
      warnings: [],
    };
  }

  if (typeof obj !== 'object' || obj === null) {
    return {
      valid: false,
      errors: ['O conteúdo colado deve ser um objeto JSON.'],
      warnings: [],
    };
  }

  if (!obj.schemaVersion) {
    warnings.push('Sem "schemaVersion". Assumindo schema 1.0.');
  } else if (String(obj.schemaVersion) !== SCHEMA_VERSION) {
    warnings.push(`Versão do schema "${obj.schemaVersion}" difere da atual (${SCHEMA_VERSION}). Algumas propriedades serão adaptadas.`);
  }

  const categoryStr = String(obj.category || 'pedra').toLowerCase().trim();
  const validCategories: MaterialCategory[] = [
    'madeira', 'granito', 'pedra', 'ferro_forjado', 'aco', 'couro', 'tecido',
    'neve', 'gelo', 'terra', 'lama', 'musgo', 'pele_humana'
  ];
  let catKey: MaterialCategory = 'pedra';
  if (categoryStr === 'stone') catKey = 'pedra';
  else if (categoryStr === 'wood') catKey = 'madeira';
  else if (categoryStr === 'granite') catKey = 'granito';
  else if (categoryStr === 'wrought_iron' || categoryStr === 'iron') catKey = 'ferro_forjado';
  else if (categoryStr === 'steel') catKey = 'aco';
  else if (categoryStr === 'leather') catKey = 'couro';
  else if (categoryStr === 'cloth' || categoryStr === 'fabric') catKey = 'tecido';
  else if (categoryStr === 'snow') catKey = 'neve';
  else if (categoryStr === 'ice') catKey = 'gelo';
  else if (categoryStr === 'dirt' || categoryStr === 'soil') catKey = 'terra';
  else if (categoryStr === 'mud') catKey = 'lama';
  else if (categoryStr === 'moss') catKey = 'musgo';
  else if (categoryStr === 'human_skin' || categoryStr === 'skin') catKey = 'pele_humana';
  else if (validCategories.includes(categoryStr as MaterialCategory)) {
    catKey = categoryStr as MaterialCategory;
  } else {
    warnings.push(`Categoria "${obj.category}" não mapeada diretamente; mantida como "${categoryStr}".`);
    catKey = categoryStr as MaterialCategory;
  }

  let resolution: PBRResolution = 2048;
  const numRes = Number(obj.resolution);
  if (numRes === 1024 || numRes === 2048 || numRes === 4096) {
    resolution = numRes;
  } else {
    warnings.push(`Resolução ${obj.resolution} inválida. Ajustada para 2048px.`);
  }

  let normalConvention: NormalConvention = 'directx';
  const normStr = String(obj.normalConvention || '').toLowerCase();
  if (normStr === 'opengl' || normStr === 'gl' || normStr === '+y') {
    normalConvention = 'opengl';
  } else if (normStr === 'directx' || normStr === 'dx' || normStr === '-y') {
    normalConvention = 'directx';
  } else {
    warnings.push(`Convenção de normal "${obj.normalConvention}" não reconhecida. Ajustada para DirectX (-Y).`);
  }

  const clamp = (val: any, min: number, max: number, defaultVal: number): number => {
    const num = Number(val);
    if (isNaN(num)) return defaultVal;
    return Math.max(min, Math.min(max, num));
  };

  const delight = clamp(obj.deLighting ?? obj.delightIntensity, 0, 100, 30);
  const scaleMeters = clamp(obj.physicalScaleMeters, 0.1, 10.0, 2.0);

  let reliefIntensity = clamp(obj.heightReliefIntensity, 0, 200, 100);
  if (obj.physicalDisplacementMm !== undefined && obj.heightReliefIntensity === undefined) {
    const mm = Number(obj.physicalDisplacementMm);
    if (!isNaN(mm) && scaleMeters > 0) {
      reliefIntensity = clamp(Math.round((mm / (scaleMeters * 25.0)) * 100), 0, 200, 100);
    }
  }

  const parsedParams: MaterialParameters = {
    name: obj.name ? String(obj.name) : 'Material Importado',
    category: catKey,
    description: obj.description ? String(obj.description) : (obj.prompt ? String(obj.prompt) : 'Material importado via Smart Preset'),
    prompt: obj.prompt ? String(obj.prompt) : undefined,
    aging: clamp(obj.aging, 0, 100, 50),
    wear: clamp(obj.wear, 0, 100, 40),
    roughness: clamp(obj.roughness, 0, 100, 50),
    wetness: clamp(obj.wetness, 0, 100, 0),
    dirt: clamp(obj.dirt, 0, 100, 10),
    oxidation: clamp(obj.oxidation, 0, 100, 0),
    imperfections: clamp(obj.imperfections, 0, 100, 30),
    detailScale: clamp(obj.detailScale, 0.1, 4.0, 1.0),
    chromaticVar: clamp(obj.colorVariation ?? obj.chromaticVar, 0, 100, 20),
    microDetail: clamp(obj.microDetail, 0, 100, 50),
    seamless: Boolean(obj.seamless ?? true),
    seamlessOffsetBlend: Boolean(obj.seamlessOffsetBlend ?? true),
    resolution,
    delightIntensity: delight,
    physicalScaleMeters: scaleMeters,
    heightReliefIntensity: reliefIntensity,
    normalConvention,
  };

  let parsedRenderer: Partial<RendererState> = {};
  if (obj.renderer && typeof obj.renderer === 'object') {
    const r = obj.renderer;

    let geom: any = 'sphere';
    if (['sphere', 'plane', 'cube', 'shader_ball'].includes(r.geometry)) {
      geom = r.geometry;
    }

    parsedRenderer = {
      geometry: geom,
      environment: r.environment ? String(r.environment) : 'neutral_studio',
      exposure: clamp(r.exposure, 0.2, 3.0, 1.2),
      azimuth: clamp(r.azimuth, 0, 360, 45),
      elevation: clamp(r.elevation, 0, 90, 45),
      lightIntensity: clamp(r.lightIntensity, 0.1, 5.0, 1.2),
      uvScale: clamp(r.uvScale, 0.25, 10.0, 1.0),
      normalIntensity: clamp(r.normalIntensity, 0.0, 3.0, 1.0),
      autoRotate: Boolean(r.autoRotate ?? false),
    };

    if (r.toggles && typeof r.toggles === 'object') {
      parsedRenderer.toggles = {
        useAlbedo: Boolean(r.toggles.useAlbedo ?? true),
        useNormal: Boolean(r.toggles.useNormal ?? true),
        useRoughness: Boolean(r.toggles.useRoughness ?? true),
        useMetallic: Boolean(r.toggles.useMetallic ?? true),
        useAO: Boolean(r.toggles.useAO ?? true),
        useHeight: Boolean(r.toggles.useHeight ?? true),
      };
    }
  }

  return {
    valid: errors.length === 0,
    errors,
    warnings,
    parsedParams,
    parsedRenderer,
  };
}

```

---

### Componente Principal da Aplicação (`App.tsx`)

#### `/workspace/App.tsx`

```
import React, { useState, useEffect } from 'react';
import {
  MaterialParameters,
  PBRMaps,
  MaterialVersion,
  ViewMode,
  MaterialCategory,
  PBRResolution,
  SyntheticTestMaterialId,
  RendererState,
} from './types';
import { MATERIAL_PRESETS } from './constants';
import { generatePBRMaps } from './services/mapGenerator';
import { SYNTHETIC_TEST_MATERIALS, generateSyntheticAlbedoCanvas } from './services/syntheticMaterials';
import { PBRMapGrid } from './components/PBRMapGrid';
import { WebGL3DViewer } from './components/WebGL3DViewer';
import { Tiling3x3Preview } from './components/Tiling3x3Preview';
import { QualityInspector } from './components/QualityInspector';
import { VersionCompareModal } from './components/VersionCompareModal';
import { IntroModal } from './components/IntroModal';
import { PresetModal } from './components/PresetModal';
import { Flow } from 'flow-sdk';
import {
  Sliders,
  Sparkles,
  Layers,
  Box,
  GitCompare,
  Info,
  RotateCcw,
  Upload,
  Trees,
  Mountain,
  Shield,
  Bookmark,
  Grid,
  Snowflake,
  Zap,
  Globe,
  Droplets,
  Leaf,
  User,
  Hammer,
  Sun,
  Ruler,
  Maximize2,
  FileCheck,
  FlaskConical,
  Compass,
  FileCode,
} from 'lucide-react';

const PRESET_ICONS: Record<string, React.ReactNode> = {
  Trees: <Trees size={14} />,
  Mountain: <Mountain size={14} />,
  Layers: <Layers size={14} />,
  Hammer: <Hammer size={14} />,
  Shield: <Shield size={14} />,
  Bookmark: <Bookmark size={14} />,
  Grid: <Grid size={14} />,
  Snowflake: <Snowflake size={14} />,
  Zap: <Zap size={14} />,
  Globe: <Globe size={14} />,
  Droplets: <Droplets size={14} />,
  Leaf: <Leaf size={14} />,
  User: <User size={14} />,
};

function generatePlaceholderAlbedo(params: MaterialParameters): string {
  const canvas = document.createElement('canvas');
  canvas.width = 512;
  canvas.height = 512;
  const ctx = canvas.getContext('2d')!;

  let baseColor = '#475569';
  if (params.category === 'madeira') baseColor = '#78350f';
  else if (params.category === 'granito') baseColor = '#334155';
  else if (params.category === 'pedra') baseColor = '#475569';
  else if (params.category === 'ferro_forjado') baseColor = '#1e293b';
  else if (params.category === 'aco') baseColor = '#64748b';
  else if (params.category === 'couro') baseColor = '#581c87';
  else if (params.category === 'tecido') baseColor = '#7c2d12';
  else if (params.category === 'neve') baseColor = '#f8fafc';
  else if (params.category === 'gelo') baseColor = '#38bdf8';
  else if (params.category === 'terra') baseColor = '#3f2e21';
  else if (params.category === 'lama') baseColor = '#1c130c';
  else if (params.category === 'musgo') baseColor = '#14532d';
  else if (params.category === 'pele_humana') baseColor = '#d97706';

  ctx.fillStyle = baseColor;
  ctx.fillRect(0, 0, 512, 512);

  const imgData = ctx.getImageData(0, 0, 512, 512);
  const p = imgData.data;
  for (let i = 0; i < p.length; i += 4) {
    const n = (Math.random() - 0.5) * 35 * (params.microDetail / 100);
    p[i] = Math.min(255, Math.max(0, p[i] + n));
    p[i + 1] = Math.min(255, Math.max(0, p[i + 1] + n));
    p[i + 2] = Math.min(255, Math.max(0, p[i + 2] + n));
  }
  ctx.putImageData(imgData, 0, 0);

  return canvas.toDataURL('image/png');
}

export function App() {
  const [params, setParams] = useState<MaterialParameters>(MATERIAL_PRESETS.madeira.params);
  const [viewMode, setViewMode] = useState<ViewMode>('maps');
  const [currentMaps, setCurrentMaps] = useState<PBRMaps | null>(null);
  const [isGenerating, setIsGenerating] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [history, setHistory] = useState<MaterialVersion[]>([]);
  const [currentVersion, setCurrentVersion] = useState<MaterialVersion | null>(null);

  const [rendererState, setRendererState] = useState<RendererState>({
    geometry: 'sphere',
    environment: 'neutral_studio',
    exposure: 1.1,
    azimuth: 45,
    elevation: 45,
    lightIntensity: 1.2,
    uvScale: 1.0,
    normalIntensity: 1.0,
    autoRotate: false,
    toggles: {
      useAlbedo: true,
      useNormal: true,
      useRoughness: true,
      useMetallic: true,
      useAO: true,
      useHeight: true,
    },
  });

  const [showIntro, setShowIntro] = useState(true);
  const [showCompareModal, setShowCompareModal] = useState(false);
  const [showPresetModal, setShowPresetModal] = useState(false);

  useEffect(() => {
    const initDefault = async () => {
      try {
        const baseAlbedo = generatePlaceholderAlbedo(params);
        const maps = await generatePBRMaps(baseAlbedo, params);
        const initialVer: MaterialVersion = {
          id: 'v_init_' + Date.now(),
          timestamp: Date.now(),
          name: `${MATERIAL_PRESETS.madeira.name} (Inicial)`,
          params: { ...params },
          maps,
        };
        setCurrentMaps(maps);
        setCurrentVersion(initialVer);
        setHistory([initialVer]);
      } catch (err) {
        console.error('Error generating initial placeholder maps', err);
      }
    };
    initDefault();
  }, []);

  const updateParam = <K extends keyof MaterialParameters>(key: K, value: MaterialParameters[K]) => {
    setParams((prev) => ({ ...prev, [key]: value }));
  };

  const handleSelectPreset = (cat: MaterialCategory) => {
    const preset = MATERIAL_PRESETS[cat];
    if (preset) {
      setParams({ ...preset.params });
    }
  };

  const handleSelectSyntheticMaterial = async (synthId: SyntheticTestMaterialId) => {
    const synth = SYNTHETIC_TEST_MATERIALS[synthId];
    if (!synth) return;

    try {
      setIsGenerating(true);
      setParams({ ...synth.params });

      const synthCanvas = generateSyntheticAlbedoCanvas(synthId, 1024, 1024);
      const synthAlbedoUrl = synthCanvas.toDataURL('image/png');

      const pbrMaps = await generatePBRMaps(synthAlbedoUrl, synth.params);

      const newVer: MaterialVersion = {
        id: 'synth_' + Date.now(),
        timestamp: Date.now(),
        name: `Sintético: ${synth.name}`,
        params: { ...synth.params },
        maps: pbrMaps,
      };

      setCurrentMaps(pbrMaps);
      setCurrentVersion(newVer);
      setHistory((prev) => [...prev, newVer]);
    } catch (err) {
      console.error(err);
    } finally {
      setIsGenerating(false);
    }
  };

  const handleGenerateMaterial = async () => {
    setIsGenerating(true);
    setErrorMsg(null);

    try {
      const presetInfo = MATERIAL_PRESETS[params.category];
      const baseHint = presetInfo ? presetInfo.promptHint : '';

      const promptParts = [
        `orthographic top-down flat material scan of ${params.category} surface`,
        params.description,
        baseHint,
        `aging degree: ${params.aging}%, wear and tear: ${params.wear}%, surface roughness: ${params.roughness}%`,
        `wetness gloss: ${params.wetness}%, dirt grime: ${params.dirt}%, oxidation rust patina: ${params.oxidation}%`,
        `natural surface imperfections: ${params.imperfections}%, micro detail intensity: ${params.microDetail}%`,
        params.seamless ? 'seamless tileable material pattern, infinite repeat' : 'flat surface scan',
        'completely flat neutral diffuse lighting, zero directional cast shadows, zero perspective, AAA game engine PBR texture reference standard',
      ];

      const fullPrompt = promptParts.filter(Boolean).join(', ');

      const genOptions: any = {
        prompt: fullPrompt,
        aspectRatio: '1:1',
        modelDisplayName: '🍌 Nano Banana 2.1',
      };

      if (params.referenceImage?.mediaId) {
        genOptions.referenceImageMediaIds = [params.referenceImage.mediaId];
      }

      const result = await Flow.generate.image(genOptions);
      const albedoDataUrl = `data:${result.mimeType};base64,${result.base64}`;

      const pbrMaps = await generatePBRMaps(albedoDataUrl, params);

      const newVersion: MaterialVersion = {
        id: 'ver_' + Date.now(),
        timestamp: Date.now(),
        name: `${MATERIAL_PRESETS[params.category]?.name || 'Material'} #${history.length + 1}`,
        params: { ...params },
        maps: pbrMaps,
        mediaId: result.mediaId,
      };

      setCurrentMaps(pbrMaps);
      setCurrentVersion(newVersion);
      setHistory((prev) => [...prev, newVersion]);
    } catch (err: any) {
      console.error('Error generating material:', err);
      setErrorMsg(err.message || 'Falha ao gerar o material. Tente novamente.');
    } finally {
      setIsGenerating(false);
    }
  };

  return (
    <div className="flex flex-col h-full bg-slate-950 text-slate-100 font-sans select-none overflow-hidden">
      {showIntro && <IntroModal onClose={() => setShowIntro(false)} />}
      {showCompareModal && (
        <VersionCompareModal
          versions={history}
          currentVersion={currentVersion}
          onClose={() => setShowCompareModal(false)}
          onSelectVersion={(v) => {
            setParams({ ...v.params });
            setCurrentMaps(v.maps);
            setCurrentVersion(v);
          }}
        />
      )}
      {showPresetModal && (
        <PresetModal
          currentParams={params}
          currentRenderer={rendererState}
          onApplyPreset={(newParams, newRenderer) => {
            setParams(newParams);
            if (newRenderer) {
              setRendererState((prev) => ({ ...prev, ...newRenderer }));
            }
          }}
          onClose={() => setShowPresetModal(false)}
        />
      )}

      {/* Top Action Bar */}
      <div className="bg-slate-900 border-b border-slate-800 px-3 py-2 flex items-center justify-between shrink-0 overflow-x-auto gap-2">
        <div className="flex items-center space-x-2 overflow-x-auto py-0.5">
          <span className="text-[11px] font-mono text-slate-400 uppercase tracking-wider shrink-0 flex items-center space-x-1">
            <Layers size={13} className="text-amber-400" />
            <span>Presets:</span>
          </span>
          {(Object.keys(MATERIAL_PRESETS) as MaterialCategory[]).map((cat) => {
            const p = MATERIAL_PRESETS[cat];
            const isSelected = params.category === cat;
            return (
              <button
                key={cat}
                onClick={() => handleSelectPreset(cat)}
                className={`px-2.5 py-1 rounded-lg text-xs font-medium transition shrink-0 flex items-center space-x-1.5 ${
                  isSelected
                    ? 'bg-amber-500 text-slate-950 font-bold shadow'
                    : 'bg-slate-950 hover:bg-slate-800 text-slate-300 border border-slate-800'
                }`}
              >
                {PRESET_ICONS[p.iconName] || <Layers size={14} />}
                <span>{p.name}</span>
              </button>
            );
          })}
        </div>

        <div className="flex items-center space-x-2 shrink-0">
          <button
            onClick={() => setShowPresetModal(true)}
            className="px-2.5 py-1 bg-amber-500/10 hover:bg-amber-500 text-amber-400 hover:text-slate-950 border border-amber-500/30 rounded-lg text-xs font-bold flex items-center space-x-1.5 transition shadow-xs"
            title="Importar / Exportar Configurações via JSON"
          >
            <FileCode size={14} />
            <span>Smart Preset JSON</span>
          </button>
          <button
            onClick={() => setShowCompareModal(true)}
            className="px-2.5 py-1 bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 rounded-lg text-xs font-medium flex items-center space-x-1 transition"
          >
            <GitCompare size={14} className="text-amber-400" />
            <span className="hidden sm:inline">Comparar A/B</span>
          </button>
        </div>
      </div>

      {/* Main Split Layout */}
      <div className="flex-1 flex flex-col md:flex-row h-full min-h-0 overflow-hidden">
        {/* Workspace Main Display */}
        <main className="order-1 md:order-2 shrink-0 min-h-[300px] max-h-[50vh] md:max-h-none md:min-h-0 md:flex-1 overflow-hidden flex flex-col bg-slate-950 p-4 space-y-3">
          <div className="flex-1 min-h-0 overflow-hidden">
            {currentMaps && (
              viewMode === 'maps' ? (
                <PBRMapGrid maps={currentMaps} materialName={params.name || 'Material Nórdico'} />
              ) : (
                <WebGL3DViewer
                  maps={currentMaps}
                  physicalScaleMeters={params.physicalScaleMeters}
                  heightReliefIntensity={params.heightReliefIntensity}
                  normalConvention={params.normalConvention}
                  initialGeometry={rendererState.geometry}
                  initialExposure={rendererState.exposure}
                  initialAzimuth={rendererState.azimuth}
                  initialNormalIntensity={rendererState.normalIntensity}
                  initialAutoRotate={rendererState.autoRotate}
                  initialToggles={rendererState.toggles}
                />
              )
            )}
          </div>
        </main>
      </div>
    </div>
  );
}

export default App;

```

---

Todo o código-fonte do **AGI Material Studio** foi compilado e verificado sem erros no ambiente do Google Flow.