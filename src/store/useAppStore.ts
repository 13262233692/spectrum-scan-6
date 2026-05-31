import { create } from 'zustand'
import type {
  SDRDevice,
  DeviceConfig,
  SignalConfig,
  DemodConfig,
  RecordConfig,
  SpectrumFrame,
  DeviceStatusInfo,
  RecordStatusInfo,
  PeakInfo,
  MarkerInfo
} from '../types/sdr'
import {
  DeviceStatus,
  RecordStatus,
  WindowFunction,
  DemodMode,
  ColorPreset
} from '../types/sdr'

interface AppState {
  devices: SDRDevice[]
  selectedDevice: SDRDevice | null
  deviceConfig: DeviceConfig
  signalConfig: SignalConfig
  demodConfig: DemodConfig
  recordConfig: RecordConfig
  deviceStatus: DeviceStatusInfo
  recordStatus: RecordStatusInfo
  spectrumFrames: SpectrumFrame[]
  maxFrames: number
  peaks: PeakInfo[]
  markers: MarkerInfo[]
  colorPreset: ColorPreset
  sidebarOpen: boolean
  settingsOpen: boolean
}

interface AppActions {
  setDevices: (devices: SDRDevice[]) => void
  selectDevice: (device: SDRDevice | null) => void
  updateDeviceConfig: (config: Partial<DeviceConfig>) => void
  updateSignalConfig: (config: Partial<SignalConfig>) => void
  updateDemodConfig: (config: Partial<DemodConfig>) => void
  updateRecordConfig: (config: Partial<RecordConfig>) => void
  setDeviceStatus: (status: Partial<DeviceStatusInfo>) => void
  setRecordStatus: (status: Partial<RecordStatusInfo>) => void
  addSpectrumFrame: (frame: SpectrumFrame) => void
  clearSpectrumFrames: () => void
  setPeaks: (peaks: PeakInfo[]) => void
  addMarker: (marker: MarkerInfo) => void
  removeMarker: (id: string) => void
  updateMarker: (id: string, updates: Partial<MarkerInfo>) => void
  setColorPreset: (preset: ColorPreset) => void
  toggleSidebar: () => void
  toggleSettings: () => void
  connectDevice: () => Promise<void>
  disconnectDevice: () => Promise<void>
  startStreaming: () => Promise<void>
  stopStreaming: () => Promise<void>
  startRecording: () => Promise<void>
  stopRecording: () => Promise<void>
  setupTauriEvents: () => () => void
}

export const useAppStore = create<AppState & AppActions>((set, get) => ({
  devices: [],
  selectedDevice: null,
  deviceConfig: {
    deviceId: '',
    frequency: 100000000,
    sampleRate: 2560000,
    bandwidth: 2000000,
    gain: 30,
    antenna: 'RX',
    ppm: 0,
    directSampling: false,
    offsetTuning: false
  },
  signalConfig: {
    fftSize: 2048,
    windowFunction: WindowFunction.HAMMING,
    overlap: 50,
    average: 1,
    minDb: -100,
    maxDb: 0,
    updateRate: 30,
    autoRange: false
  },
  demodConfig: {
    enabled: false,
    mode: DemodMode.WFM,
    frequency: 0,
    bandwidth: 180000,
    squelch: -60,
    volume: 70,
    stereo: true,
    deemphasis: 75
  },
  recordConfig: {
    enabled: false,
    path: '',
    filename: '',
    format: 'wav',
    bitDepth: 16,
    compression: false,
    maxSize: 1073741824,
    maxDuration: 3600
  },
  deviceStatus: {
    deviceId: '',
    status: DeviceStatus.DISCONNECTED,
    signal: 0,
    temperature: 0,
    droppedSamples: 0,
    usbSpeed: '',
    error: null
  },
  recordStatus: {
    status: RecordStatus.IDLE,
    filename: '',
    startTime: 0,
    duration: 0,
    size: 0,
    error: null
  },
  spectrumFrames: [],
  maxFrames: 100,
  peaks: [],
  markers: [],
  colorPreset: ColorPreset.VIRIDIS,
  sidebarOpen: true,
  settingsOpen: false,

  setDevices: (devices) => set({ devices }),

  selectDevice: (device) => set({
    selectedDevice: device,
    deviceConfig: device
      ? { ...get().deviceConfig, deviceId: device.id }
      : { ...get().deviceConfig, deviceId: '' }
  }),

  updateDeviceConfig: (config) => set((state) => ({
    deviceConfig: { ...state.deviceConfig, ...config }
  })),

  updateSignalConfig: (config) => set((state) => ({
    signalConfig: { ...state.signalConfig, ...config }
  })),

  updateDemodConfig: (config) => set((state) => ({
    demodConfig: { ...state.demodConfig, ...config }
  })),

  updateRecordConfig: (config) => set((state) => ({
    recordConfig: { ...state.recordConfig, ...config }
  })),

  setDeviceStatus: (status) => set((state) => ({
    deviceStatus: { ...state.deviceStatus, ...status }
  })),

  setRecordStatus: (status) => set((state) => ({
    recordStatus: { ...state.recordStatus, ...status }
  })),

  addSpectrumFrame: (frame) => set((state) => {
    const frames = [...state.spectrumFrames, frame]
    if (frames.length > state.maxFrames) {
      frames.shift()
    }
    return { spectrumFrames: frames }
  }),

  clearSpectrumFrames: () => set({ spectrumFrames: [] }),

  setPeaks: (peaks) => set({ peaks }),

  addMarker: (marker) => set((state) => ({
    markers: [...state.markers, marker]
  })),

  removeMarker: (id) => set((state) => ({
    markers: state.markers.filter((m) => m.id !== id)
  })),

  updateMarker: (id, updates) => set((state) => ({
    markers: state.markers.map((m) =>
      m.id === id ? { ...m, ...updates } : m
    )
  })),

  setColorPreset: (preset) => set({ colorPreset: preset }),

  toggleSidebar: () => set((state) => ({ sidebarOpen: !state.sidebarOpen })),

  toggleSettings: () => set((state) => ({ settingsOpen: !state.settingsOpen })),

  connectDevice: async () => {
    const { selectedDevice, updateDeviceConfig } = get()
    if (!selectedDevice) return

    set({ deviceStatus: { ...get().deviceStatus, status: DeviceStatus.CONNECTING } })

    try {
      // Tauri调用将在这里实现
      // await invoke('connect_device', { deviceId: selectedDevice.id })
      updateDeviceConfig({ deviceId: selectedDevice.id })
      set({ deviceStatus: { ...get().deviceStatus, status: DeviceStatus.CONNECTED, error: null } })
    } catch (error) {
      set({
        deviceStatus: {
          ...get().deviceStatus,
          status: DeviceStatus.ERROR,
          error: error instanceof Error ? error.message : '连接失败'
        }
      })
    }
  },

  disconnectDevice: async () => {
    try {
      // await invoke('disconnect_device')
      set({
        deviceStatus: { ...get().deviceStatus, status: DeviceStatus.DISCONNECTED, error: null }
      })
    } catch (error) {
      set({
        deviceStatus: {
          ...get().deviceStatus,
          status: DeviceStatus.ERROR,
          error: error instanceof Error ? error.message : '断开失败'
        }
      })
    }
  },

  startStreaming: async () => {
    try {
      // await invoke('start_streaming', { config: get().deviceConfig })
      set({ deviceStatus: { ...get().deviceStatus, status: DeviceStatus.STREAMING } })
    } catch (error) {
      set({
        deviceStatus: {
          ...get().deviceStatus,
          status: DeviceStatus.ERROR,
          error: error instanceof Error ? error.message : '启动流失败'
        }
      })
    }
  },

  stopStreaming: async () => {
    try {
      // await invoke('stop_streaming')
      set({ deviceStatus: { ...get().deviceStatus, status: DeviceStatus.CONNECTED } })
    } catch (error) {
      set({
        deviceStatus: {
          ...get().deviceStatus,
          status: DeviceStatus.ERROR,
          error: error instanceof Error ? error.message : '停止流失败'
        }
      })
    }
  },

  startRecording: async () => {
    try {
      // await invoke('start_recording', { config: get().recordConfig })
      set({
        recordStatus: {
          ...get().recordStatus,
          status: RecordStatus.RECORDING,
          startTime: Date.now(),
          error: null
        }
      })
    } catch (error) {
      set({
        recordStatus: {
          ...get().recordStatus,
          status: RecordStatus.ERROR,
          error: error instanceof Error ? error.message : '开始录制失败'
        }
      })
    }
  },

  stopRecording: async () => {
    try {
      // await invoke('stop_recording')
      set({
        recordStatus: {
          ...get().recordStatus,
          status: RecordStatus.STOPPED
        }
      })
    } catch (error) {
      set({
        recordStatus: {
          ...get().recordStatus,
          status: RecordStatus.ERROR,
          error: error instanceof Error ? error.message : '停止录制失败'
        }
      })
    }
  },

  setupTauriEvents: () => {
    const unlistenFns: Array<() => void> = []

    // Tauri事件监听器将在这里实现
    // listen('spectrum_data', (event) => {
    //   get().addSpectrumFrame(event.payload as SpectrumFrame)
    // })
    // listen('device_status', (event) => {
    //   get().setDeviceStatus(event.payload as Partial<DeviceStatusInfo>)
    // })
    // listen('record_status', (event) => {
    //   get().setRecordStatus(event.payload as Partial<RecordStatusInfo>)
    // })

    return () => {
      unlistenFns.forEach((fn) => fn())
    }
  }
}))
