import { useState } from 'react';
import {
  X,
  Cpu,
  Monitor,
  Volume2,
  Usb,
  Radio,
  Palette,
  Headphones,
  Speaker,
  Mic,
  Save,
  RotateCcw,
} from 'lucide-react';

interface SettingsDialogProps {
  isOpen: boolean;
  onClose: () => void;
  onSave?: () => void;
}

type TabType = 'device' | 'display' | 'audio';

const Toggle = ({ checked, onChange, label }: {
  checked: boolean;
  onChange: () => void;
  label: string;
}) => (
  <label className="flex items-center justify-between cursor-pointer">
    <span className="text-sm text-sdr-text">{label}</span>
    <div onClick={onChange} className={`w-11 h-6 rounded-full transition-colors ${checked ? 'bg-sdr-primary' : 'bg-sdr-surface-light'}`}>
      <div className={`w-5 h-5 bg-white rounded-full shadow transition-transform ${checked ? 'translate-x-5' : 'translate-x-0.5'} mt-0.5`} />
    </div>
  </label>
);

const SelectField = ({ label, value, onChange, options }: {
  label: string;
  value: string | number;
  onChange: (v: string) => void;
  options: { value: string | number; label: string }[];
}) => (
  <div className="space-y-2">
    <label className="text-sm text-sdr-text-muted">{label}</label>
    <select value={value} onChange={(e) => onChange(e.target.value)}
      className="w-full bg-sdr-bg border border-sdr-surface-light rounded-lg px-3 py-2 text-sdr-text">
      {options.map((opt) => <option key={opt.value} value={opt.value}>{opt.label}</option>)}
    </select>
  </div>
);

const InputField = ({ label, value, onChange, min, max }: {
  label: string;
  value: number;
  onChange: (v: number) => void;
  min?: number;
  max?: number;
}) => (
  <div className="space-y-2">
    <label className="text-sm text-sdr-text-muted">{label}</label>
    <input type="number" min={min} max={max} value={value}
      onChange={(e) => onChange(parseInt(e.target.value) || 0)}
      className="w-full bg-sdr-bg border border-sdr-surface-light rounded-lg px-3 py-2 text-sdr-text" />
  </div>
);

const SectionHeader = ({ icon: Icon, title }: { icon: any; title: string }) => (
  <div className="flex items-center gap-2 text-sdr-accent font-medium mb-4">
    <Icon className="w-4 h-4" /> {title}
  </div>
);

const deviceOpts = {
  types: [
    { value: 'rtl-sdr', label: 'RTL-SDR' },
    { value: 'hackrf', label: 'HackRF One' },
    { value: 'bladeRF', label: 'bladeRF' },
    { value: 'usrp', label: 'USRP' },
  ],
  buffers: [
    { value: 8192, label: '8192' },
    { value: 16384, label: '16384' },
    { value: 32768, label: '32768' },
    { value: 65536, label: '65536' },
  ],
};

const displayOpts = {
  themes: [
    { value: 'dark', label: '深色' },
    { value: 'light', label: '浅色' },
    { value: 'high-contrast', label: '高对比度' },
  ],
  colors: [
    { value: 'viridis', label: 'Viridis' },
    { value: 'plasma', label: 'Plasma' },
    { value: 'inferno', label: 'Inferno' },
    { value: 'jet', label: 'Jet' },
  ],
  fftStyles: [
    { value: 'line', label: '线条' },
    { value: 'filled', label: '填充' },
    { value: 'bars', label: '柱状' },
  ],
};

const audioOpts = {
  devices: [
    { value: 'default', label: '默认输出设备' },
    { value: 'speaker', label: '扬声器' },
    { value: 'headphones', label: '耳机' },
  ],
  sampleRates: [
    { value: 44100, label: '44100 Hz' },
    { value: 48000, label: '48000 Hz' },
    { value: 96000, label: '96000 Hz' },
  ],
};

export default function SettingsDialog({ isOpen, onClose, onSave }: SettingsDialogProps) {
  const [activeTab, setActiveTab] = useState<TabType>('device');
  const [device, setDevice] = useState({ type: 'rtl-sdr', index: 0, buffer: 16384, ppm: 0, direct: false, offset: true, bias: false });
  const [display, setDisplay] = useState({ theme: 'dark', colors: 'viridis', fft: 'line', fps: 30, grid: true, peak: true });
  const [audio, setAudio] = useState({ out: 'default', rate: 48000, vol: 80, agc: true, agcTh: -30, agcGain: 20, nr: false });

  const tabs = [
    { id: 'device' as TabType, label: '设备配置', icon: <Cpu className="w-4 h-4" /> },
    { id: 'display' as TabType, label: '显示配置', icon: <Monitor className="w-4 h-4" /> },
    { id: 'audio' as TabType, label: '音频配置', icon: <Volume2 className="w-4 h-4" /> },
  ];

  const handleReset = () => {
    setDevice({ type: 'rtl-sdr', index: 0, buffer: 16384, ppm: 0, direct: false, offset: true, bias: false });
    setDisplay({ theme: 'dark', colors: 'viridis', fft: 'line', fps: 30, grid: true, peak: true });
    setAudio({ out: 'default', rate: 48000, vol: 80, agc: true, agcTh: -30, agcGain: 20, nr: false });
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 bg-black/60 backdrop-blur-sm flex items-center justify-center z-50">
      <div className="bg-sdr-surface rounded-xl shadow-2xl w-[700px] max-h-[80vh] flex flex-col border border-sdr-surface-light">
        <div className="flex items-center justify-between p-4 border-b border-sdr-surface-light">
          <h2 className="text-xl font-semibold text-sdr-text">设置</h2>
          <button onClick={onClose} className="p-2 hover:bg-sdr-surface-light rounded-lg">
            <X className="w-5 h-5 text-sdr-text-muted" />
          </button>
        </div>

        <div className="flex border-b border-sdr-surface-light">
          {tabs.map((tab) => (
            <button key={tab.id} onClick={() => setActiveTab(tab.id)}
              className={`flex items-center gap-2 px-6 py-3 font-medium transition-colors ${
                activeTab === tab.id
                  ? 'text-sdr-primary border-b-2 border-sdr-primary bg-sdr-bg/50'
                  : 'text-sdr-text-muted hover:text-sdr-text hover:bg-sdr-bg/30'
              }`}>
              {tab.icon} {tab.label}
            </button>
          ))}
        </div>

        <div className="flex-1 overflow-y-auto p-6">
          {activeTab === 'device' && (
            <div className="space-y-5">
              <SectionHeader icon={Usb} title="设备选择" />
              <div className="grid grid-cols-2 gap-4">
                <SelectField label="设备类型" value={device.type}
                  onChange={(v) => setDevice({ ...device, type: v })} options={deviceOpts.types} />
                <InputField label="设备索引" value={device.index} min={0}
                  onChange={(v) => setDevice({ ...device, index: v })} />
              </div>
              <SectionHeader icon={Radio} title="射频参数" />
              <div className="grid grid-cols-2 gap-4">
                <SelectField label="缓冲区大小" value={device.buffer}
                  onChange={(v) => setDevice({ ...device, buffer: parseInt(v) })} options={deviceOpts.buffers} />
                <InputField label="PPM 校正" value={device.ppm}
                  onChange={(v) => setDevice({ ...device, ppm: v })} />
              </div>
              <div className="space-y-3">
                <Toggle checked={device.direct} onChange={() => setDevice({ ...device, direct: !device.direct })} label="直接采样模式" />
                <Toggle checked={device.offset} onChange={() => setDevice({ ...device, offset: !device.offset })} label="偏移调谐" />
                <Toggle checked={device.bias} onChange={() => setDevice({ ...device, bias: !device.bias })} label="Bias Tee 供电" />
              </div>
            </div>
          )}

          {activeTab === 'display' && (
            <div className="space-y-5">
              <SectionHeader icon={Palette} title="外观设置" />
              <div className="grid grid-cols-2 gap-4">
                <SelectField label="主题" value={display.theme}
                  onChange={(v) => setDisplay({ ...display, theme: v })} options={displayOpts.themes} />
                <SelectField label="瀑布图配色" value={display.colors}
                  onChange={(v) => setDisplay({ ...display, colors: v })} options={displayOpts.colors} />
              </div>
              <div className="grid grid-cols-2 gap-4">
                <SelectField label="FFT 样式" value={display.fft}
                  onChange={(v) => setDisplay({ ...display, fft: v })} options={displayOpts.fftStyles} />
                <InputField label="刷新率 (fps)" value={display.fps} min={1} max={60}
                  onChange={(v) => setDisplay({ ...display, fps: v })} />
              </div>
              <div className="space-y-3">
                <Toggle checked={display.grid} onChange={() => setDisplay({ ...display, grid: !display.grid })} label="显示网格" />
                <Toggle checked={display.peak} onChange={() => setDisplay({ ...display, peak: !display.peak })} label="峰值保持" />
              </div>
            </div>
          )}

          {activeTab === 'audio' && (
            <div className="space-y-5">
              <SectionHeader icon={Headphones} title="输出设备" />
              <div className="grid grid-cols-2 gap-4">
                <SelectField label="音频输出" value={audio.out}
                  onChange={(v) => setAudio({ ...audio, out: v })} options={audioOpts.devices} />
                <SelectField label="采样率" value={audio.rate}
                  onChange={(v) => setAudio({ ...audio, rate: parseInt(v) })} options={audioOpts.sampleRates} />
              </div>
              <SectionHeader icon={Speaker} title="音量控制" />
              <div className="space-y-2">
                <div className="flex justify-between text-sm">
                  <span className="text-sdr-text-muted">主音量</span>
                  <span className="text-sdr-text font-mono">{audio.vol}%</span>
                </div>
                <input type="range" min="0" max="100" value={audio.vol}
                  onChange={(e) => setAudio({ ...audio, vol: parseInt(e.target.value) })}
                  className="w-full h-2 bg-sdr-bg rounded-lg appearance-none cursor-pointer accent-sdr-accent" />
              </div>
              <SectionHeader icon={Mic} title="音频处理" />
              <div className="space-y-3">
                <Toggle checked={audio.agc} onChange={() => setAudio({ ...audio, agc: !audio.agc })} label="自动增益控制 (AGC)" />
                {audio.agc && (
                  <div className="grid grid-cols-2 gap-4 ml-4">
                    <InputField label="AGC 阈值 (dB)" value={audio.agcTh}
                      onChange={(v) => setAudio({ ...audio, agcTh: v })} />
                    <InputField label="AGC 增益 (dB)" value={audio.agcGain}
                      onChange={(v) => setAudio({ ...audio, agcGain: v })} />
                  </div>
                )}
                <Toggle checked={audio.nr} onChange={() => setAudio({ ...audio, nr: !audio.nr })} label="降噪" />
              </div>
            </div>
          )}
        </div>

        <div className="flex items-center justify-between p-4 border-t border-sdr-surface-light">
          <button onClick={handleReset}
            className="flex items-center gap-2 px-4 py-2 text-sdr-text-muted hover:text-sdr-text hover:bg-sdr-surface-light rounded-lg transition-colors">
            <RotateCcw className="w-4 h-4" /> 重置默认
          </button>
          <div className="flex items-center gap-3">
            <button onClick={onClose} className="px-4 py-2 text-sdr-text-muted hover:text-sdr-text hover:bg-sdr-surface-light rounded-lg">取消</button>
            <button onClick={() => { onSave?.(); onClose(); }}
              className="flex items-center gap-2 px-6 py-2 bg-sdr-primary hover:bg-blue-600 text-white font-medium rounded-lg">
              <Save className="w-4 h-4" /> 保存设置
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
