import { useState, useEffect, useRef, useCallback } from 'react';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface SpectrumDataEvent {
  frequency: number[];
  power: number[];
  centerFreq: number;
  sampleRate: number;
  timestamp: number;
}

export interface SpectrumData {
  frequencies: Float32Array;
  powers: Float32Array;
  centerFreq: number;
  sampleRate: number;
  timestamp: number;
  peakFreq: number;
  peakPower: number;
}

export interface WaterfallLine {
  powers: Uint8Array;
  timestamp: number;
}

const MAX_WATERFALL_LINES = 1024;
const MIN_DB = -100;
const MAX_DB = 0;

export function useSpectrumData(bufferSize: number = 1024) {
  const [spectrumData, setSpectrumData] = useState<SpectrumData | null>(null);
  const [waterfallData, setWaterfallData] = useState<WaterfallLine[]>([]);
  const [isStreaming, setIsStreaming] = useState(false);

  const unlistenRef = useRef<UnlistenFn | null>(null);
  const spectrumBufferRef = useRef<Float32Array | null>(null);
  const freqBufferRef = useRef<Float32Array | null>(null);
  const waterfallBufferRef = useRef<WaterfallLine[]>([]);

  const powerToColorIndex = useCallback((power: number): number => {
    const clamped = Math.max(MIN_DB, Math.min(MAX_DB, power));
    const normalized = (clamped - MIN_DB) / (MAX_DB - MIN_DB);
    return Math.floor(normalized * 255);
  }, []);

  const findPeak = useCallback((powers: Float32Array, frequencies: Float32Array) => {
    let maxIndex = 0;
    let maxPower = -Infinity;
    for (let i = 0; i < powers.length; i++) {
      if (powers[i] > maxPower) {
        maxPower = powers[i];
        maxIndex = i;
      }
    }
    return {
      peakFreq: frequencies[maxIndex] || 0,
      peakPower: maxPower,
    };
  }, []);

  const processSpectrumData = useCallback((event: SpectrumDataEvent): SpectrumData => {
    const len = event.frequency.length;

    if (!freqBufferRef.current || freqBufferRef.current.length !== len) {
      freqBufferRef.current = new Float32Array(len);
      spectrumBufferRef.current = new Float32Array(len);
    }

    const freqBuf = freqBufferRef.current!;
    const powerBuf = spectrumBufferRef.current!;

    for (let i = 0; i < len; i++) {
      freqBuf[i] = event.frequency[i];
      powerBuf[i] = event.power[i];
    }

    const { peakFreq, peakPower } = findPeak(powerBuf, freqBuf);

    return {
      frequencies: freqBuf,
      powers: powerBuf,
      centerFreq: event.centerFreq,
      sampleRate: event.sampleRate,
      timestamp: event.timestamp,
      peakFreq,
      peakPower,
    };
  }, [findPeak]);

  const addWaterfallLine = useCallback((powers: Float32Array, timestamp: number) => {
    const colorData = new Uint8Array(powers.length);
    for (let i = 0; i < powers.length; i++) {
      colorData[i] = powerToColorIndex(powers[i]);
    }

    const line: WaterfallLine = {
      powers: colorData,
      timestamp,
    };

    waterfallBufferRef.current.unshift(line);
    if (waterfallBufferRef.current.length > MAX_WATERFALL_LINES) {
      waterfallBufferRef.current.pop();
    }

    setWaterfallData([...waterfallBufferRef.current]);
  }, [powerToColorIndex]);

  const clearData = useCallback(() => {
    setSpectrumData(null);
    setWaterfallData([]);
    waterfallBufferRef.current = [];
    spectrumBufferRef.current = null;
    freqBufferRef.current = null;
  }, []);

  useEffect(() => {
    const setupListener = async () => {
      unlistenRef.current = await listen<SpectrumDataEvent>(
        'sdr://spectrum-data',
        (event) => {
          const data = processSpectrumData(event.payload);
          setSpectrumData(data);
          addWaterfallLine(data.powers, data.timestamp);
          setIsStreaming(true);
        }
      );
    };

    setupListener();

    const timeout = setTimeout(() => {
      if (!spectrumData) {
        generateMockData();
      }
    }, 1000);

    return () => {
      unlistenRef.current?.();
      clearTimeout(timeout);
    };
  }, [processSpectrumData, addWaterfallLine, spectrumData]);

  const generateMockData = useCallback(() => {
    const len = bufferSize;
    const mockFreq: number[] = [];
    const mockPower: number[] = [];
    const centerFreq = 100e6;
    const sampleRate = 2.56e6;
    const startFreq = centerFreq - sampleRate / 2;
    const step = sampleRate / len;

    for (let i = 0; i < len; i++) {
      mockFreq.push(startFreq + i * step);
      const noise = (Math.random() - 0.5) * 10;
      const peak = i > len * 0.45 && i < len * 0.55
        ? Math.sin((i - len * 0.5) / (len * 0.05)) * 30 - 40
        : -90;
      mockPower.push(Math.max(MIN_DB, Math.min(MAX_DB, peak + noise)));
    }

    const mockEvent: SpectrumDataEvent = {
      frequency: mockFreq,
      power: mockPower,
      centerFreq,
      sampleRate,
      timestamp: Date.now(),
    };

    const data = processSpectrumData(mockEvent);
    setSpectrumData(data);
    addWaterfallLine(data.powers, data.timestamp);
    setIsStreaming(true);

    const interval = setInterval(() => {
      for (let i = 0; i < len; i++) {
        const noise = (Math.random() - 0.5) * 10;
        const peak = i > len * 0.45 && i < len * 0.55
          ? Math.sin((i - len * 0.5) / (len * 0.05)) * 30 - 40 + (Math.random() - 0.5) * 5
          : -90 + (Math.random() - 0.5) * 3;
        mockPower[i] = Math.max(MIN_DB, Math.min(MAX_DB, peak + noise));
      }

      const dynamicEvent: SpectrumDataEvent = {
        ...mockEvent,
        power: [...mockPower],
        timestamp: Date.now(),
      };

      const dynamicData = processSpectrumData(dynamicEvent);
      setSpectrumData(dynamicData);
      addWaterfallLine(dynamicData.powers, dynamicData.timestamp);
    }, 1000 / 30);

    return () => clearInterval(interval);
  }, [bufferSize, processSpectrumData, addWaterfallLine]);

  return {
    spectrumData,
    waterfallData,
    isStreaming,
    clearData,
    MIN_DB,
    MAX_DB,
    MAX_WATERFALL_LINES,
  };
}
