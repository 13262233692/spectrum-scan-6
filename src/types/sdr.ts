export enum WindowFunction {
  HAMMING = 'hamming',
  HANN = 'hann',
  BLACKMAN = 'blackman',
  RECTANGULAR = 'rectangular',
  KAISER = 'kaiser',
  FLAT_TOP = 'flat_top'
}

export enum DemodMode {
  AM = 'am',
  FM = 'fm',
  WFM = 'wfm',
  LSB = 'lsb',
  USB = 'usb',
  CW = 'cw',
  RAW = 'raw'
}

export enum DeviceStatus {
  DISCONNECTED = 'disconnected',
  CONNECTING = 'connecting',
  CONNECTED = 'connected',
  STREAMING = 'streaming',
  ERROR = 'error'
}

export enum RecordStatus {
  IDLE = 'idle',
  RECORDING = 'recording',
  PAUSED = 'paused',
  STOPPED = 'stopped',
  ERROR = 'error'
}

export enum ColorPreset {
  VIRIDIS = 'viridis',
  PLASMA = 'plasma',
  INFERNO = 'inferno',
  RAINBOW = 'rainbow',
  THERMAL = 'thermal',
  HOT = 'hot'
}

export interface SDRDevice {
  id: string
  name: string
  type: string
  serial: string
  minFrequency: number
  maxFrequency: number
  sampleRates: number[]
  bandwidths: number[]
  gains: number[]
  antennas: string[]
}

export interface DeviceConfig {
  deviceId: string
  frequency: number
  sampleRate: number
  bandwidth: number
  gain: number
  antenna: string
  ppm: number
  directSampling: boolean
  offsetTuning: boolean
}

export interface SignalConfig {
  fftSize: number
  windowFunction: WindowFunction
  overlap: number
  average: number
  minDb: number
  maxDb: number
  updateRate: number
  autoRange: boolean
}

export interface DemodConfig {
  enabled: boolean
  mode: DemodMode
  frequency: number
  bandwidth: number
  squelch: number
  volume: number
  stereo: boolean
  deemphasis: number
}

export interface RecordConfig {
  enabled: boolean
  path: string
  filename: string
  format: string
  bitDepth: number
  compression: boolean
  maxSize: number
  maxDuration: number
}

export interface SpectrumFrame {
  timestamp: number
  frequencyStart: number
  frequencyEnd: number
  binCount: number
  data: Float32Array
  minDb: number
  maxDb: number
  avgDb: number
}

export interface DeviceStatusInfo {
  deviceId: string
  status: DeviceStatus
  signal: number
  temperature: number
  droppedSamples: number
  usbSpeed: string
  error: string | null
}

export interface RecordStatusInfo {
  status: RecordStatus
  filename: string
  startTime: number
  duration: number
  size: number
  error: string | null
}

export interface PeakInfo {
  frequency: number
  db: number
  bandwidth: number
  mode?: string
}

export interface MarkerInfo {
  id: string
  frequency: number
  color: string
  label: string
}
