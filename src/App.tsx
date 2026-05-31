import { useState } from 'react';
import {
  Menu,
  Settings,
  FileText,
  HelpCircle,
  Download,
  Upload,
  Wifi,
  BarChart3,
  Radio,
} from 'lucide-react';
import ControlPanel from './components/ControlPanel';
import DeviceStatus from './components/DeviceStatus';
import RecordToolbar from './components/RecordToolbar';
import SettingsDialog from './components/SettingsDialog';

function App() {
  const [isRunning, setIsRunning] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const [deviceConnected] = useState(true);

  const handleStart = () => setIsRunning(true);
  const handleStop = () => setIsRunning(false);

  return (
    <div className="h-screen flex flex-col bg-sdr-bg text-sdr-text overflow-hidden">
      <header className="bg-sdr-surface border-b border-sdr-surface-light px-4 py-2 flex items-center justify-between shrink-0">
        <div className="flex items-center gap-4">
          <div className="relative">
            <button
              onClick={() => setMenuOpen(!menuOpen)}
              className="p-2 hover:bg-sdr-surface-light rounded-lg transition-colors"
            >
              <Menu className="w-5 h-5 text-sdr-text" />
            </button>
            {menuOpen && (
              <div className="absolute top-full left-0 mt-1 bg-sdr-surface border border-sdr-surface-light rounded-lg shadow-xl py-2 min-w-48 z-50">
                <button className="w-full px-4 py-2 text-left text-sm hover:bg-sdr-surface-light flex items-center gap-2">
                  <FileText className="w-4 h-4" /> 新建会话
                </button>
                <button className="w-full px-4 py-2 text-left text-sm hover:bg-sdr-surface-light flex items-center gap-2">
                  <Download className="w-4 h-4" /> 导入配置
                </button>
                <button className="w-full px-4 py-2 text-left text-sm hover:bg-sdr-surface-light flex items-center gap-2">
                  <Upload className="w-4 h-4" /> 导出配置
                </button>
                <div className="border-t border-sdr-surface-light my-1" />
                <button
                  onClick={() => {
                    setSettingsOpen(true);
                    setMenuOpen(false);
                  }}
                  className="w-full px-4 py-2 text-left text-sm hover:bg-sdr-surface-light flex items-center gap-2"
                >
                  <Settings className="w-4 h-4" /> 设置
                </button>
                <button className="w-full px-4 py-2 text-left text-sm hover:bg-sdr-surface-light flex items-center gap-2">
                  <HelpCircle className="w-4 h-4" /> 帮助
                </button>
              </div>
            )}
          </div>
          <div className="flex items-center gap-2">
            <Radio className="w-6 h-6 text-sdr-accent" />
            <h1 className="text-xl font-bold bg-gradient-to-r from-sdr-accent to-sdr-primary bg-clip-text text-transparent">
              Spectrum Scan
            </h1>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={() => setSettingsOpen(true)}
            className="p-2 hover:bg-sdr-surface-light rounded-lg transition-colors"
          >
            <Settings className="w-5 h-5 text-sdr-text-muted" />
          </button>
          <div className="flex items-center gap-2 px-3 py-1.5 bg-sdr-bg rounded-lg">
            <Wifi
              className={`w-4 h-4 ${deviceConnected ? 'text-sdr-success' : 'text-sdr-danger'}`}
            />
            <span className="text-sm text-sdr-text-muted">
              {deviceConnected ? '已连接' : '未连接'}
            </span>
          </div>
        </div>
      </header>

      <DeviceStatus
        isConnected={deviceConnected}
        deviceName="RTL-SDR Blog V3"
        signalStrength={75}
        sampleRate="2.048M"
        centerFreq={100.0}
        packetLoss={0}
        bufferUsage={45}
      />

      <div className="flex-1 flex overflow-hidden">
        <aside className="w-72 shrink-0">
          <ControlPanel
            onStart={handleStart}
            onStop={handleStop}
            isRunning={isRunning}
          />
        </aside>

        <main className="flex-1 flex flex-col bg-sdr-bg">
          <div className="flex-1 p-4 flex flex-col gap-4">
            <div className="flex-1 bg-sdr-surface rounded-xl border border-sdr-surface-light overflow-hidden">
              <div className="p-3 border-b border-sdr-surface-light flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <BarChart3 className="w-4 h-4 text-sdr-accent" />
                  <span className="text-sm font-medium text-sdr-text">频谱图</span>
                </div>
                <div className="flex items-center gap-2 text-xs text-sdr-text-muted">
                  <span>FFT: 2048</span>
                  <span>•</span>
                  <span>窗函数: hann</span>
                </div>
              </div>
              <div className="h-full p-4 flex items-center justify-center">
                <div className="text-center text-sdr-text-muted">
                  <BarChart3 className="w-16 h-16 mx-auto mb-3 opacity-30" />
                  <p className="text-lg">频谱可视化区域</p>
                  <p className="text-sm mt-1">点击"开始"按钮开始接收信号</p>
                </div>
              </div>
            </div>

            <div className="h-48 bg-sdr-surface rounded-xl border border-sdr-surface-light overflow-hidden">
              <div className="p-3 border-b border-sdr-surface-light">
                <span className="text-sm font-medium text-sdr-text">瀑布图</span>
              </div>
              <div className="h-full p-4 flex items-center justify-center">
                <p className="text-sdr-text-muted text-sm">瀑布图显示区域</p>
              </div>
            </div>
          </div>

          <RecordToolbar />
        </main>

        <aside className="w-64 shrink-0 bg-sdr-surface border-l border-sdr-surface-light flex flex-col">
          <div className="p-4 border-b border-sdr-surface-light">
            <h3 className="text-sm font-semibold text-sdr-text">信号信息</h3>
          </div>
          <div className="flex-1 overflow-y-auto p-4 space-y-4">
            <div className="bg-sdr-bg rounded-lg p-3 space-y-2">
              <div className="text-xs text-sdr-text-muted">当前频率</div>
              <div className="text-lg font-mono text-sdr-accent">100.000 MHz</div>
            </div>
            <div className="bg-sdr-bg rounded-lg p-3 space-y-2">
              <div className="text-xs text-sdr-text-muted">信号强度</div>
              <div className="text-lg font-mono text-sdr-success">-45.3 dBm</div>
            </div>
            <div className="bg-sdr-bg rounded-lg p-3 space-y-2">
              <div className="text-xs text-sdr-text-muted">信噪比</div>
              <div className="text-lg font-mono text-sdr-warning">28.5 dB</div>
            </div>
            <div className="bg-sdr-bg rounded-lg p-3 space-y-2">
              <div className="text-xs text-sdr-text-muted">解调模式</div>
              <div className="text-lg font-mono text-sdr-primary">FM</div>
            </div>
            <div className="bg-sdr-bg rounded-lg p-3 space-y-2">
              <div className="text-xs text-sdr-text-muted">扫描范围</div>
              <div className="text-sm font-mono text-sdr-text">99.0 - 101.0 MHz</div>
            </div>
            <div className="bg-sdr-bg rounded-lg p-3 space-y-2">
              <div className="text-xs text-sdr-text-muted">频谱步进</div>
              <div className="text-sm font-mono text-sdr-text">1 kHz</div>
            </div>
          </div>
        </aside>
      </div>

      <footer className="bg-sdr-surface border-t border-sdr-surface-light px-4 py-1.5 flex items-center justify-between text-xs text-sdr-text-muted shrink-0">
        <div className="flex items-center gap-4">
          <span>Spectrum Scan v0.1.0</span>
          <span>•</span>
          <span>采样率: 2.048 MHz</span>
        </div>
        <div className="flex items-center gap-4">
          <span>CPU: 12%</span>
          <span>•</span>
          <span>内存: 256 MB</span>
          <span>•</span>
          <span>FPS: 30</span>
        </div>
      </footer>

      <SettingsDialog
        isOpen={settingsOpen}
        onClose={() => setSettingsOpen(false)}
        onSave={() => console.log('Settings saved')}
      />
    </div>
  );
}

export default App;
