import {
  Cpu,
  Wifi,
  WifiOff,
  Signal,
  Activity,
  Radio,
  AlertTriangle,
  HardDrive,
} from 'lucide-react';

interface DeviceStatusProps {
  isConnected?: boolean;
  deviceName?: string;
  signalStrength?: number;
  sampleRate?: string;
  centerFreq?: number;
  packetLoss?: number;
  bufferUsage?: number;
}

export default function DeviceStatus({
  isConnected = false,
  deviceName = '未连接',
  signalStrength = 0,
  sampleRate = '2.048M',
  centerFreq = 100.0,
  packetLoss = 0,
  bufferUsage = 0,
}: DeviceStatusProps) {
  const signalBars = Array.from({ length: 10 }, (_, i) => {
    const threshold = (i + 1) * 10;
    return signalStrength >= threshold;
  });

  const getSignalColor = (level: number) => {
    if (level > 70) return 'bg-sdr-success';
    if (level > 40) return 'bg-sdr-warning';
    return 'bg-sdr-danger';
  };

  const getBufferColor = (usage: number) => {
    if (usage > 80) return 'bg-sdr-danger';
    if (usage > 50) return 'bg-sdr-warning';
    return 'bg-sdr-success';
  };

  return (
    <div className="bg-sdr-surface border-b border-sdr-surface-light p-3">
      <div className="flex items-center justify-between flex-wrap gap-4">
        <div className="flex items-center gap-6">
          <div className="flex items-center gap-2">
            <div
              className={`w-3 h-3 rounded-full ${
                isConnected ? 'bg-sdr-success animate-pulse-slow' : 'bg-sdr-danger'
              }`}
            />
            <span className="text-sm text-sdr-text-muted">
              {isConnected ? '已连接' : '未连接'}
            </span>
            {isConnected ? (
              <Wifi className="w-4 h-4 text-sdr-success" />
            ) : (
              <WifiOff className="w-4 h-4 text-sdr-danger" />
            )}
          </div>

          <div className="flex items-center gap-2">
            <Cpu className="w-4 h-4 text-sdr-primary" />
            <span className="text-sm text-sdr-text font-medium">{deviceName}</span>
          </div>
        </div>

        <div className="flex items-center gap-6">
          <div className="flex items-center gap-2">
            <Signal className="w-4 h-4 text-sdr-text-muted" />
            <div className="flex items-end gap-0.5 h-5">
              {signalBars.map((active, i) => (
                <div
                  key={i}
                  className={`w-1.5 rounded-sm transition-all ${
                    active ? getSignalColor(signalStrength) : 'bg-sdr-surface-light'
                  }`}
                  style={{ height: `${(i + 1) * 2}px` }}
                />
              ))}
            </div>
            <span className="text-sm font-mono text-sdr-text">
              {signalStrength.toFixed(0)}%
            </span>
          </div>

          <div className="flex items-center gap-2">
            <Activity className="w-4 h-4 text-sdr-accent" />
            <span className="text-sm text-sdr-text-muted">采样率:</span>
            <span className="text-sm font-mono text-sdr-text">{sampleRate}Hz</span>
          </div>

          <div className="flex items-center gap-2">
            <Radio className="w-4 h-4 text-sdr-primary" />
            <span className="text-sm text-sdr-text-muted">中心频率:</span>
            <span className="text-sm font-mono text-sdr-text">
              {centerFreq.toFixed(1)} MHz
            </span>
          </div>

          <div className="flex items-center gap-2">
            <AlertTriangle
              className={`w-4 h-4 ${
                packetLoss > 0 ? 'text-sdr-warning' : 'text-sdr-text-muted'
              }`}
            />
            <span className="text-sm text-sdr-text-muted">丢包:</span>
            <span
              className={`text-sm font-mono ${
                packetLoss > 0 ? 'text-sdr-warning' : 'text-sdr-text'
              }`}
            >
              {packetLoss}
            </span>
          </div>

          <div className="flex items-center gap-2">
            <HardDrive className="w-4 h-4 text-sdr-text-muted" />
            <span className="text-sm text-sdr-text-muted">缓冲区:</span>
            <div className="w-24 h-2 bg-sdr-bg rounded-full overflow-hidden">
              <div
                className={`h-full ${getBufferColor(bufferUsage)} transition-all duration-300`}
                style={{ width: `${bufferUsage}%` }}
              />
            </div>
            <span className="text-sm font-mono text-sdr-text">
              {bufferUsage.toFixed(0)}%
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
