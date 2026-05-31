export interface FrequencyParts {
  value: number
  unit: string
  decimals: number
}

export function formatFrequency(
  frequency: number,
  decimals: number = 3
): string {
  const parts = getFrequencyParts(frequency, decimals)
  return `${parts.value.toFixed(parts.decimals)} ${parts.unit}`
}

export function getFrequencyParts(
  frequency: number,
  maxDecimals: number = 3
): FrequencyParts {
  const absFreq = Math.abs(frequency)

  if (absFreq >= 1e9) {
    return {
      value: frequency / 1e9,
      unit: 'GHz',
      decimals: Math.min(maxDecimals, 3)
    }
  } else if (absFreq >= 1e6) {
    return {
      value: frequency / 1e6,
      unit: 'MHz',
      decimals: Math.min(maxDecimals, 3)
    }
  } else if (absFreq >= 1e3) {
    return {
      value: frequency / 1e3,
      unit: 'kHz',
      decimals: Math.min(maxDecimals, 2)
    }
  } else {
    return {
      value: frequency,
      unit: 'Hz',
      decimals: 0
    }
  }
}

export function parseFrequency(frequencyStr: string): number | null {
  const match = frequencyStr.trim().match(/^([\d.]+)\s*(Hz|kHz|MHz|GHz)?$/i)
  if (!match) return null

  const value = parseFloat(match[1])
  if (isNaN(value)) return null

  const unit = (match[2] || 'Hz').toLowerCase()
  const multipliers: Record<string, number> = {
    hz: 1,
    khz: 1e3,
    mhz: 1e6,
    ghz: 1e9
  }

  return value * (multipliers[unit] || 1)
}

export function formatDb(db: number, decimals: number = 1): string {
  return `${db.toFixed(decimals)} dB`
}

export function formatDbm(dbm: number, decimals: number = 1): string {
  return `${dbm.toFixed(decimals)} dBm`
}

export function amplitudeToDb(amplitude: number, reference: number = 1.0): number {
  if (amplitude <= 0) return -Infinity
  return 20 * Math.log10(amplitude / reference)
}

export function powerToDb(power: number, reference: number = 1.0): number {
  if (power <= 0) return -Infinity
  return 10 * Math.log10(power / reference)
}

export function dbToAmplitude(db: number, reference: number = 1.0): number {
  return reference * Math.pow(10, db / 20)
}

export function dbToPower(db: number, reference: number = 1.0): number {
  return reference * Math.pow(10, db / 10)
}

export function calculateAverageDb(data: Float32Array | number[]): number {
  if (data.length === 0) return -Infinity

  let sum = 0
  let validCount = 0

  for (let i = 0; i < data.length; i++) {
    const value = data[i]
    if (isFinite(value) && !isNaN(value)) {
      sum += value
      validCount++
    }
  }

  if (validCount === 0) return -Infinity
  return sum / validCount
}

export function calculatePeakDb(data: Float32Array | number[]): number {
  if (data.length === 0) return -Infinity

  let peak = -Infinity
  for (let i = 0; i < data.length; i++) {
    if (data[i] > peak && isFinite(data[i])) {
      peak = data[i]
    }
  }
  return peak
}

export function calculateMinDb(data: Float32Array | number[]): number {
  if (data.length === 0) return Infinity

  let min = Infinity
  for (let i = 0; i < data.length; i++) {
    if (data[i] < min && isFinite(data[i])) {
      min = data[i]
    }
  }
  return min
}

export function formatDuration(seconds: number, includeMs: boolean = false): string {
  if (!isFinite(seconds) || seconds < 0) {
    return includeMs ? '00:00:00.000' : '00:00:00'
  }

  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  const secs = Math.floor(seconds % 60)
  const ms = Math.floor((seconds % 1) * 1000)

  const hoursStr = hours.toString().padStart(2, '0')
  const minutesStr = minutes.toString().padStart(2, '0')
  const secsStr = secs.toString().padStart(2, '0')

  if (includeMs) {
    const msStr = ms.toString().padStart(3, '0')
    return `${hoursStr}:${minutesStr}:${secsStr}.${msStr}`
  }

  return `${hoursStr}:${minutesStr}:${secsStr}`
}

export function formatTime(timestamp: number): string {
  const date = new Date(timestamp)
  const hours = date.getHours().toString().padStart(2, '0')
  const minutes = date.getMinutes().toString().padStart(2, '0')
  const seconds = date.getSeconds().toString().padStart(2, '0')
  return `${hours}:${minutes}:${seconds}`
}

export function formatDateTime(timestamp: number): string {
  const date = new Date(timestamp)
  const year = date.getFullYear()
  const month = (date.getMonth() + 1).toString().padStart(2, '0')
  const day = date.getDate().toString().padStart(2, '0')
  const hours = date.getHours().toString().padStart(2, '0')
  const minutes = date.getMinutes().toString().padStart(2, '0')
  const seconds = date.getSeconds().toString().padStart(2, '0')
  return `${year}-${month}-${day} ${hours}:${minutes}:${seconds}`
}

export function formatFileSize(bytes: number): string {
  if (bytes === 0) return '0 B'
  if (!isFinite(bytes) || bytes < 0) return '0 B'

  const k = 1024
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))

  return `${(bytes / Math.pow(k, i)).toFixed(2)} ${units[i]}`
}

export function binToFrequency(
  binIndex: number,
  binCount: number,
  freqStart: number,
  freqEnd: number
): number {
  const binWidth = (freqEnd - freqStart) / binCount
  return freqStart + binIndex * binWidth + binWidth / 2
}

export function frequencyToBin(
  frequency: number,
  binCount: number,
  freqStart: number,
  freqEnd: number
): number {
  const binWidth = (freqEnd - freqStart) / binCount
  return Math.floor((frequency - freqStart) / binWidth)
}

export function normalizeDb(
  dbValue: number,
  minDb: number,
  maxDb: number
): number {
  const clamped = Math.max(minDb, Math.min(maxDb, dbValue))
  return (clamped - minDb) / (maxDb - minDb)
}

export function calculateSNR(signalDb: number, noiseFloorDb: number): number {
  return signalDb - noiseFloorDb
}

export function formatSNR(snrDb: number): string {
  return `${snrDb.toFixed(1)} dB`
}
