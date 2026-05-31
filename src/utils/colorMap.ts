import { ColorPreset } from '../types/sdr'

export interface RGB {
  r: number
  g: number
  b: number
}

export interface ColorStop {
  position: number
  color: RGB
}

const viridisStops: ColorStop[] = [
  { position: 0.0, color: { r: 68, g: 1, b: 84 } },
  { position: 0.2, color: { r: 72, g: 40, b: 120 } },
  { position: 0.4, color: { r: 62, g: 74, b: 137 } },
  { position: 0.6, color: { r: 49, g: 104, b: 142 } },
  { position: 0.7, color: { r: 38, g: 130, b: 142 } },
  { position: 0.8, color: { r: 31, g: 158, b: 137 } },
  { position: 0.9, color: { r: 53, g: 183, b: 121 } },
  { position: 0.95, color: { r: 109, g: 205, b: 89 } },
  { position: 1.0, color: { r: 253, g: 231, b: 37 } }
]

const plasmaStops: ColorStop[] = [
  { position: 0.0, color: { r: 12, g: 7, b: 134 } },
  { position: 0.2, color: { r: 62, g: 3, b: 168 } },
  { position: 0.4, color: { r: 102, g: 37, b: 164 } },
  { position: 0.6, color: { r: 140, g: 70, b: 146 } },
  { position: 0.75, color: { r: 189, g: 98, b: 107 } },
  { position: 0.9, color: { r: 237, g: 133, b: 56 } },
  { position: 1.0, color: { r: 240, g: 249, b: 33 } }
]

const infernoStops: ColorStop[] = [
  { position: 0.0, color: { r: 0, g: 0, b: 4 } },
  { position: 0.2, color: { r: 31, g: 12, b: 72 } },
  { position: 0.4, color: { r: 79, g: 22, b: 109 } },
  { position: 0.6, color: { r: 134, g: 45, b: 115 } },
  { position: 0.75, color: { r: 189, g: 77, b: 86 } },
  { position: 0.9, color: { r: 237, g: 129, b: 39 } },
  { position: 1.0, color: { r: 252, g: 255, b: 164 } }
]

const rainbowStops: ColorStop[] = [
  { position: 0.0, color: { r: 139, g: 0, b: 139 } },
  { position: 0.16, color: { r: 0, g: 0, b: 255 } },
  { position: 0.33, color: { r: 0, g: 255, b: 255 } },
  { position: 0.5, color: { r: 0, g: 255, b: 0 } },
  { position: 0.66, color: { r: 255, g: 255, b: 0 } },
  { position: 0.83, color: { r: 255, g: 127, b: 0 } },
  { position: 1.0, color: { r: 255, g: 0, b: 0 } }
]

const thermalStops: ColorStop[] = [
  { position: 0.0, color: { r: 0, g: 0, b: 0 } },
  { position: 0.2, color: { r: 0, g: 0, b: 139 } },
  { position: 0.4, color: { r: 0, g: 20, b: 255 } },
  { position: 0.6, color: { r: 0, g: 255, b: 255 } },
  { position: 0.8, color: { r: 0, g: 255, b: 0 } },
  { position: 0.9, color: { r: 255, g: 255, b: 0 } },
  { position: 1.0, color: { r: 255, g: 0, b: 0 } }
]

const hotStops: ColorStop[] = [
  { position: 0.0, color: { r: 0, g: 0, b: 0 } },
  { position: 0.3, color: { r: 127, g: 0, b: 0 } },
  { position: 0.5, color: { r: 255, g: 0, b: 0 } },
  { position: 0.75, color: { r: 255, g: 127, b: 0 } },
  { position: 0.9, color: { r: 255, g: 255, b: 0 } },
  { position: 1.0, color: { r: 255, g: 255, b: 255 } }
]

const colorPresets: Record<ColorPreset, ColorStop[]> = {
  [ColorPreset.VIRIDIS]: viridisStops,
  [ColorPreset.PLASMA]: plasmaStops,
  [ColorPreset.INFERNO]: infernoStops,
  [ColorPreset.RAINBOW]: rainbowStops,
  [ColorPreset.THERMAL]: thermalStops,
  [ColorPreset.HOT]: hotStops
}

function interpolateColor(c1: RGB, c2: RGB, t: number): RGB {
  return {
    r: Math.round(c1.r + (c2.r - c1.r) * t),
    g: Math.round(c1.g + (c2.g - c1.g) * t),
    b: Math.round(c1.b + (c2.b - c1.b) * t)
  }
}

export function getColorFromStops(stops: ColorStop[], value: number): RGB {
  const clampedValue = Math.max(0, Math.min(1, value))

  if (stops.length === 0) {
    return { r: 0, g: 0, b: 0 }
  }

  if (clampedValue <= stops[0].position) {
    return stops[0].color
  }

  if (clampedValue >= stops[stops.length - 1].position) {
    return stops[stops.length - 1].color
  }

  for (let i = 1; i < stops.length; i++) {
    if (clampedValue <= stops[i].position) {
      const prev = stops[i - 1]
      const curr = stops[i]
      const t = (clampedValue - prev.position) / (curr.position - prev.position)
      return interpolateColor(prev.color, curr.color, t)
    }
  }

  return stops[stops.length - 1].color
}

export function dbToColor(
  dbValue: number,
  minDb: number,
  maxDb: number,
  preset: ColorPreset = ColorPreset.VIRIDIS
): RGB {
  const normalized = (dbValue - minDb) / (maxDb - minDb)
  const stops = colorPresets[preset]
  return getColorFromStops(stops, normalized)
}

export function dbToRgbString(
  dbValue: number,
  minDb: number,
  maxDb: number,
  preset: ColorPreset = ColorPreset.VIRIDIS
): string {
  const color = dbToColor(dbValue, minDb, maxDb, preset)
  return `rgb(${color.r}, ${color.g}, ${color.b})`
}

export function dbToHexString(
  dbValue: number,
  minDb: number,
  maxDb: number,
  preset: ColorPreset = ColorPreset.VIRIDIS
): string {
  const color = dbToColor(dbValue, minDb, maxDb, preset)
  return `#${color.r.toString(16).padStart(2, '0')}${color.g.toString(16).padStart(2, '0')}${color.b.toString(16).padStart(2, '0')}`
}

export function createColorLUT(
  size: number,
  _minDb: number,
  _maxDb: number,
  preset: ColorPreset = ColorPreset.VIRIDIS
): Uint8ClampedArray {
  const lut = new Uint8ClampedArray(size * 4)
  const stops = colorPresets[preset]

  for (let i = 0; i < size; i++) {
    const t = i / (size - 1)
    const color = getColorFromStops(stops, t)
    const idx = i * 4
    lut[idx] = color.r
    lut[idx + 1] = color.g
    lut[idx + 2] = color.b
    lut[idx + 3] = 255
  }

  return lut
}

export function getColorPresetName(preset: ColorPreset): string {
  const names: Record<ColorPreset, string> = {
    [ColorPreset.VIRIDIS]: 'Viridis',
    [ColorPreset.PLASMA]: 'Plasma',
    [ColorPreset.INFERNO]: 'Inferno',
    [ColorPreset.RAINBOW]: 'Rainbow',
    [ColorPreset.THERMAL]: 'Thermal',
    [ColorPreset.HOT]: 'Hot'
  }
  return names[preset]
}

export function getAvailablePresets(): ColorPreset[] {
  return Object.values(ColorPreset)
}
