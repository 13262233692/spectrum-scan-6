import { useState, useEffect } from 'react';
import {
  Circle,
  Play,
  Pause,
  Square,
  Clock,
  HardDrive,
  FileAudio,
  Trash2,
  List,
} from 'lucide-react';

interface RecordFile {
  id: string;
  name: string;
  duration: string;
  size: string;
  timestamp: string;
}

interface RecordToolbarProps {
  onRecordStart?: () => void;
  onRecordStop?: () => void;
  onPlay?: (file: RecordFile) => void;
  onDelete?: (fileId: string) => void;
}

export default function RecordToolbar({
  onRecordStart,
  onRecordStop,
  onPlay,
  onDelete,
}: RecordToolbarProps) {
  const [isRecording, setIsRecording] = useState(false);
  const [recordTime, setRecordTime] = useState(0);
  const [fileSize, setFileSize] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const [playbackProgress, setPlaybackProgress] = useState(0);
  const [showFileList, setShowFileList] = useState(false);

  const [recordedFiles] = useState<RecordFile[]>([
    { id: '1', name: 'signal_20240115_1023.h5', duration: '00:15:32', size: '245 MB', timestamp: '2024-01-15 10:23' },
    { id: '2', name: 'signal_20240115_1145.h5', duration: '00:08:45', size: '128 MB', timestamp: '2024-01-15 11:45' },
    { id: '3', name: 'signal_20240114_1630.h5', duration: '00:32:10', size: '512 MB', timestamp: '2024-01-14 16:30' },
  ]);

  useEffect(() => {
    let interval: number | undefined;
    if (isRecording) {
      interval = window.setInterval(() => {
        setRecordTime((prev) => prev + 1);
        setFileSize((prev) => prev + Math.random() * 50 + 10);
      }, 1000);
    } else {
      setRecordTime(0);
      setFileSize(0);
    }
    return () => {
      if (interval) clearInterval(interval);
    };
  }, [isRecording]);

  useEffect(() => {
    let interval: number | undefined;
    if (isPlaying && playbackProgress < 100) {
      interval = window.setInterval(() => {
        setPlaybackProgress((prev) => Math.min(100, prev + 0.5));
      }, 100);
    }
    return () => {
      if (interval) clearInterval(interval);
    };
  }, [isPlaying, playbackProgress]);

  const formatTime = (seconds: number) => {
    const h = Math.floor(seconds / 3600);
    const m = Math.floor((seconds % 3600) / 60);
    const s = seconds % 60;
    return `${h.toString().padStart(2, '0')}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  };

  const formatSize = (kb: number) => {
    if (kb < 1024) return `${kb.toFixed(1)} KB`;
    const mb = kb / 1024;
    if (mb < 1024) return `${mb.toFixed(1)} MB`;
    return `${(mb / 1024).toFixed(1)} GB`;
  };

  const toggleRecording = () => {
    if (isRecording) {
      setIsRecording(false);
      onRecordStop?.();
    } else {
      setIsRecording(true);
      onRecordStart?.();
    }
  };

  const togglePlayback = () => {
    if (playbackProgress >= 100) setPlaybackProgress(0);
    setIsPlaying(!isPlaying);
  };

  const stopPlayback = () => {
    setIsPlaying(false);
    setPlaybackProgress(0);
  };

  return (
    <div className="bg-sdr-surface border-t border-sdr-surface-light">
      <div className="flex items-center gap-4 p-3">
        <div className="flex items-center gap-2">
          <button
            onClick={toggleRecording}
            className={`flex items-center gap-2 px-4 py-2 rounded-lg font-medium transition-all ${
              isRecording
                ? 'bg-sdr-danger text-white animate-blink'
                : 'bg-sdr-danger/20 text-sdr-danger hover:bg-sdr-danger/30'
            }`}
          >
            <Circle className={`w-4 h-4 ${isRecording ? 'fill-current' : ''}`} />
            {isRecording ? '录制中...' : '录制'}
          </button>

          {isRecording && (
            <>
              <div className="flex items-center gap-2 px-3 py-2 bg-sdr-bg rounded-lg">
                <Clock className="w-4 h-4 text-sdr-warning" />
                <span className="font-mono text-sdr-text text-lg">
                  {formatTime(recordTime)}
                </span>
              </div>
              <div className="flex items-center gap-2 px-3 py-2 bg-sdr-bg rounded-lg">
                <HardDrive className="w-4 h-4 text-sdr-accent" />
                <span className="font-mono text-sdr-text">
                  {formatSize(fileSize)}
                </span>
              </div>
            </>
          )}
        </div>

        <div className="h-6 w-px bg-sdr-surface-light mx-2" />

        <div className="flex-1 flex items-center gap-3">
          <div className="flex items-center gap-1">
            <button
              onClick={togglePlayback}
              disabled={!recordedFiles.length}
              className="p-2 bg-sdr-surface-light hover:bg-sdr-primary rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {isPlaying ? (
                <Pause className="w-4 h-4 text-sdr-text" />
              ) : (
                <Play className="w-4 h-4 text-sdr-text" />
              )}
            </button>
            <button
              onClick={stopPlayback}
              disabled={!isPlaying && playbackProgress === 0}
              className="p-2 bg-sdr-surface-light hover:bg-sdr-danger rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              <Square className="w-4 h-4 text-sdr-text" />
            </button>
          </div>

          <div className="flex-1">
            <div className="relative h-2 bg-sdr-bg rounded-full overflow-hidden">
              <div
                className="absolute inset-y-0 left-0 bg-sdr-accent transition-all duration-100"
                style={{ width: `${playbackProgress}%` }}
              />
            </div>
          </div>

          <span className="text-sm font-mono text-sdr-text-muted w-20 text-right">
            {(playbackProgress * 0.6).toFixed(1)}s / 60.0s
          </span>
        </div>

        <div className="h-6 w-px bg-sdr-surface-light mx-2" />

        <button
          onClick={() => setShowFileList(!showFileList)}
          className={`flex items-center gap-2 px-3 py-2 rounded-lg transition-colors ${
            showFileList
              ? 'bg-sdr-primary text-white'
              : 'bg-sdr-surface-light text-sdr-text-muted hover:text-sdr-text'
          }`}
        >
          <List className="w-4 h-4" />
          <span className="text-sm">文件列表</span>
        </button>
      </div>

      {showFileList && (
        <div className="border-t border-sdr-surface-light max-h-48 overflow-y-auto">
          {recordedFiles.map((file) => (
            <div
              key={file.id}
              className="flex items-center justify-between px-4 py-2 hover:bg-sdr-bg transition-colors group"
            >
              <div className="flex items-center gap-3">
                <FileAudio className="w-4 h-4 text-sdr-accent" />
                <div>
                  <div className="text-sm text-sdr-text font-medium">
                    {file.name}
                  </div>
                  <div className="text-xs text-sdr-text-muted">
                    {file.timestamp} · {file.duration} · {file.size}
                  </div>
                </div>
              </div>
              <div className="flex items-center gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                <button
                  onClick={() => onPlay?.(file)}
                  className="p-1.5 hover:bg-sdr-surface-light rounded transition-colors"
                >
                  <Play className="w-3.5 h-3.5 text-sdr-success" />
                </button>
                <button
                  onClick={() => onDelete?.(file.id)}
                  className="p-1.5 hover:bg-sdr-surface-light rounded transition-colors"
                >
                  <Trash2 className="w-3.5 h-3.5 text-sdr-danger" />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
