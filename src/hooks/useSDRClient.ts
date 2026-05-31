import { useState, useCallback, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface SDRDevice {
  id: string;
  name: string;
  driver: string;
}

export interface SDRStatus {
  connected: boolean;
  device?: SDRDevice;
  frequency: number;
  sampleRate: number;
  gain: number;
  bandwidth: number;
}

export interface SDRClientState {
  status: SDRStatus;
  devices: SDRDevice[];
  loading: boolean;
  error: string | null;
}

export function useSDRClient() {
  const [state, setState] = useState<SDRClientState>({
    status: {
      connected: false,
      frequency: 100e6,
      sampleRate: 2.56e6,
      gain: 30,
      bandwidth: 2.56e6,
    },
    devices: [],
    loading: false,
    error: null,
  });

  const unlistenRef = useRef<UnlistenFn | null>(null);
  const eventListenersRef = useRef<Map<string, Set<(data: unknown) => void>>>(new Map());

  const setLoading = useCallback((loading: boolean) => {
    setState(prev => ({ ...prev, loading }));
  }, []);

  const setError = useCallback((error: string | null) => {
    setState(prev => ({ ...prev, error }));
  }, []);

  const enumerateDevices = useCallback(async (): Promise<SDRDevice[]> => {
    setLoading(true);
    try {
      const devices = await invoke<SDRDevice[]>('enumerate_devices');
      setState(prev => ({ ...prev, devices }));
      return devices;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to enumerate devices';
      setError(message);
      return [];
    } finally {
      setLoading(false);
    }
  }, [setLoading, setError]);

  const openDevice = useCallback(async (deviceId: string): Promise<boolean> => {
    setLoading(true);
    try {
      const status = await invoke<SDRStatus>('open_device', { deviceId });
      setState(prev => ({ ...prev, status }));
      return true;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to open device';
      setError(message);
      return false;
    } finally {
      setLoading(false);
    }
  }, [setLoading, setError]);

  const closeDevice = useCallback(async (): Promise<void> => {
    setLoading(true);
    try {
      await invoke('close_device');
      setState(prev => ({
        ...prev,
        status: {
          connected: false,
          frequency: 100e6,
          sampleRate: 2.56e6,
          gain: 30,
          bandwidth: 2.56e6,
        },
      }));
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to close device';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, [setLoading, setError]);

  const setFrequency = useCallback(async (freq: number): Promise<boolean> => {
    try {
      const status = await invoke<SDRStatus>('set_frequency', { freq });
      setState(prev => ({ ...prev, status }));
      return true;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to set frequency';
      setError(message);
      return false;
    }
  }, [setError]);

  const setSampleRate = useCallback(async (rate: number): Promise<boolean> => {
    try {
      const status = await invoke<SDRStatus>('set_sample_rate', { rate });
      setState(prev => ({ ...prev, status }));
      return true;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to set sample rate';
      setError(message);
      return false;
    }
  }, [setError]);

  const setGain = useCallback(async (gain: number): Promise<boolean> => {
    try {
      const status = await invoke<SDRStatus>('set_gain', { gain });
      setState(prev => ({ ...prev, status }));
      return true;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to set gain';
      setError(message);
      return false;
    }
  }, [setError]);

  const startStream = useCallback(async (): Promise<boolean> => {
    try {
      await invoke('start_spectrum_stream');
      return true;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to start stream';
      setError(message);
      return false;
    }
  }, [setError]);

  const stopStream = useCallback(async (): Promise<boolean> => {
    try {
      await invoke('stop_spectrum_stream');
      return true;
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to stop stream';
      setError(message);
      return false;
    }
  }, [setError]);

  const on = useCallback(<T>(event: string, callback: (data: T) => void) => {
    if (!eventListenersRef.current.has(event)) {
      eventListenersRef.current.set(event, new Set());
    }
    eventListenersRef.current.get(event)!.add(callback as (data: unknown) => void);
    return () => {
      eventListenersRef.current.get(event)?.delete(callback as (data: unknown) => void);
    };
  }, []);

  useEffect(() => {
    const setupListener = async () => {
      unlistenRef.current = await listen('sdr://event', (event) => {
        const { type, data } = event.payload as { type: string; data: unknown };
        const listeners = eventListenersRef.current.get(type);
        listeners?.forEach(cb => cb(data));
      });
    };
    setupListener();
    return () => {
      unlistenRef.current?.();
      eventListenersRef.current.clear();
    };
  }, []);

  return {
    ...state,
    enumerateDevices,
    openDevice,
    closeDevice,
    setFrequency,
    setSampleRate,
    setGain,
    startStream,
    stopStream,
    on,
    clearError: () => setError(null),
  };
}
