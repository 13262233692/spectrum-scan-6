import { useState } from 'react';
import {
  Radio,
  Gauge,
  Sliders,
  Play,
  Square,
  Plus,
  Minus,
  Settings2,
  Waves,
  AudioWaveform,
} from 'lucide-react';

interface ControlPanelProps {
  onStart?: () => void;
  onStop?: () => void;
  isRunning?: boolean;
}

export default function ControlPanel({
  onStart,
  onStop,
  isRunning = false,
}: ControlPanelProps) {
  const [centerFreq, setCenterFreq] = useState(100.0);
  const [sampleRate, setSampleRate] = useState('2.048M');
  const [gain, setGain] = useState(30);
  const [fftSize, setFftSize] = useState(2048);
  const [windowFunc, setWindowFunc] = useState('hann');
  const [demodMode, setDemodMode] = useState<'OFF' | 'AM' | 'FM'>('OFF');
  const [demodBandwidth, setDemodBandwidth] = useState(12.5);
  const [frequencyOffset, setFrequencyOffset] = useState(0);
  const [squelch, setSquelch] = useState(-100);

  const sampleRates = ['1.024M', '2.048M', '2.56M', '3.2M'];
  const fftSizes = [1024, 2048, 4096, 8192];
  const windowFuncs = ['hann', 'hamming', 'blackman', 'flattop'];
  const demodModes: ('OFF' | 'AM' | 'FM')[] = ['OFF', 'AM', 'FM'];

  const adjustFreq = (delta: number) => {
    setCenterFreq((prev) => Math.max(0, Math.min(9999, prev + delta)));
  };

  return (
    <div className="h-full bg-sdr-surface border-r border-sdr-surface-light flex flex-col">
      <div className="p-4 border-b border-sdr-surface-light">
        <h2 className="text-lg font-semibold text-sdr-text flex items-center gap-2">
          <Sliders className="w-5 h-5 text-sdr-accent" />
          控制面板
        </h2>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-5">
        <div className="space-y-2">
          <label className="text-sm font-medium text-sdr-text-muted flex items-center gap-2">
            <Radio className="w-4 h-4" />
            中心频率 (MHz)
          </label>
          <div className="flex items-center gap-2">
            <button
              onClick={() => adjustFreq(-0.1)}
              className="p-2 bg-sdr-surface-light hover:bg-sdr-primary rounded-lg transition-colors"
            >
              <Minus className="w-4 h-4 text-sdr-text" />
            </button>
            <input
              type="number"
              value={centerFreq}
              onChange={(e) => setCenterFreq(parseFloat(e.target.value) || 0)}
              className="flex-1 bg-sdr-bg border border-sdr-surface-light rounded-lg px-3 py-2 text-sdr-text font-mono text-center focus:outline-none focus:border-sdr-primary"
              step="0.1"
            />
            <button
              onClick={() => adjustFreq(0.1)}
              className="p-2 bg-sdr-surface-light hover:bg-sdr-primary rounded-lg transition-colors"
            >
              <Plus className="w-4 h-4 text-sdr-text" />
            </button>
          </div>
          <div className="flex gap-1">
            {[-10, -1, -0.1, 0.1, 1, 10].map((step) => (
              <button
                key={step}
                onClick={() => adjustFreq(step)}
                className="flex-1 py-1 text-xs bg-sdr-bg hover:bg-sdr-surface-light text-sdr-text-muted rounded transition-colors"
              >
                {step > 0 ? '+' : ''}
                {step}
              </button>
            ))}
          </div>
        </div>

        <div className="space-y-2">
          <label className="text-sm font-medium text-sdr-text-muted">
            采样率
          </label>
          <select
            value={sampleRate}
            onChange={(e) => setSampleRate(e.target.value)}
            className="w-full bg-sdr-bg border border-sdr-surface-light rounded-lg px-3 py-2 text-sdr-text focus:outline-none focus:border-sdr-primary"
          >
            {sampleRates.map((rate) => (
              <option key={rate} value={rate}>
                {rate} Hz
              </option>
            ))}
          </select>
        </div>

        <div className="space-y-2">
          <label className="text-sm font-medium text-sdr-text-muted flex items-center gap-2">
            <Gauge className="w-4 h-4" />
            增益: {gain} dB
          </label>
          <input
            type="range"
            min="0"
            max="60"
            value={gain}
            onChange={(e) => setGain(parseInt(e.target.value))}
            className="w-full h-2 bg-sdr-bg rounded-lg appearance-none cursor-pointer accent-sdr-primary"
          />
          <div className="flex justify-between text-xs text-sdr-text-muted">
            <span>0</span>
            <span>30</span>
            <span>60</span>
          </div>
        </div>

        <div className="space-y-2">
          <label className="text-sm font-medium text-sdr-text-muted flex items-center gap-2">
            <Settings2 className="w-4 h-4" />
            FFT 大小
          </label>
          <div className="grid grid-cols-4 gap-1">
            {fftSizes.map((size) => (
              <button
                key={size}
                onClick={() => setFftSize(size)}
                className={`py-2 text-sm rounded-lg transition-colors ${
                  fftSize === size
                    ? 'bg-sdr-primary text-white'
                    : 'bg-sdr-bg text-sdr-text-muted hover:bg-sdr-surface-light'
                }`}
              >
                {size}
              </button>
            ))}
          </div>
        </div>

        <div className="space-y-2">
          <label className="text-sm font-medium text-sdr-text-muted flex items-center gap-2">
            <Waves className="w-4 h-4" />
            窗函数
          </label>
          <div className="grid grid-cols-2 gap-1">
            {windowFuncs.map((func) => (
              <button
                key={func}
                onClick={() => setWindowFunc(func)}
                className={`py-2 text-sm rounded-lg transition-colors ${
                  windowFunc === func
                    ? 'bg-sdr-primary text-white'
                    : 'bg-sdr-bg text-sdr-text-muted hover:bg-sdr-surface-light'
                }`}
              >
                {func}
              </button>
            ))}
          </div>
        </div>

        <div className="space-y-2">
          <label className="text-sm font-medium text-sdr-text-muted flex items-center gap-2">
            <AudioWaveform className="w-4 h-4" />
            解调模式
          </label>
          <div className="grid grid-cols-3 gap-1">
            {demodModes.map((mode) => (
              <button
                key={mode}
                onClick={() => setDemodMode(mode)}
                className={`py-2 text-sm font-medium rounded-lg transition-colors ${
                  demodMode === mode
                    ? mode === 'OFF'
                      ? 'bg-sdr-surface-light text-sdr-text'
                      : 'bg-sdr-accent text-white'
                    : 'bg-sdr-bg text-sdr-text-muted hover:bg-sdr-surface-light'
                }`}
              >
                {mode}
              </button>
            ))}
          </div>
        </div>

        {demodMode !== 'OFF' && (
          <div className="space-y-4 p-3 bg-sdr-bg rounded-lg border border-sdr-surface-light">
            <div className="space-y-2">
              <label className="text-sm text-sdr-text-muted">
                解调带宽: {demodBandwidth} kHz
              </label>
              <input
                type="range"
                min="2.5"
                max="200"
                step="2.5"
                value={demodBandwidth}
                onChange={(e) => setDemodBandwidth(parseFloat(e.target.value))}
                className="w-full h-2 bg-sdr-surface rounded-lg appearance-none cursor-pointer accent-sdr-accent"
              />
            </div>
            <div className="space-y-2">
              <label className="text-sm text-sdr-text-muted">
                频偏: {frequencyOffset} Hz
              </label>
              <input
                type="range"
                min="-10000"
                max="10000"
                step="100"
                value={frequencyOffset}
                onChange={(e) => setFrequencyOffset(parseInt(e.target.value))}
                className="w-full h-2 bg-sdr-surface rounded-lg appearance-none cursor-pointer accent-sdr-accent"
              />
            </div>
            <div className="space-y-2">
              <label className="text-sm text-sdr-text-muted">
                静噪: {squelch} dB
              </label>
              <input
                type="range"
                min="-120"
                max="-40"
                step="5"
                value={squelch}
                onChange={(e) => setSquelch(parseInt(e.target.value))}
                className="w-full h-2 bg-sdr-surface rounded-lg appearance-none cursor-pointer accent-sdr-accent"
              />
            </div>
          </div>
        )}
      </div>

      <div className="p-4 border-t border-sdr-surface-light">
        {isRunning ? (
          <button
            onClick={onStop}
            className="w-full py-3 bg-sdr-danger hover:bg-red-600 text-white font-semibold rounded-lg flex items-center justify-center gap-2 transition-colors"
          >
            <Square className="w-5 h-5" />
            停止
          </button>
        ) : (
          <button
            onClick={onStart}
            className="w-full py-3 bg-sdr-success hover:bg-emerald-600 text-white font-semibold rounded-lg flex items-center justify-center gap-2 transition-colors"
          >
            <Play className="w-5 h-5" />
            开始
          </button>
        )}
      </div>
    </div>
  );
}
