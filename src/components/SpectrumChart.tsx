import { useEffect, useRef, useState, useCallback } from 'react';
import type { SpectrumData } from '@/hooks/useSpectrumData';

interface SpectrumChartProps {
  data: SpectrumData | null;
  demodFreq?: number;
  minDb?: number;
  maxDb?: number;
  onFrequencyClick?: (freq: number) => void;
}

interface ViewState {
  xOffset: number;
  xScale: number;
  yOffset: number;
  yScale: number;
}

export default function SpectrumChart({
  data,
  demodFreq,
  minDb = -100,
  maxDb = 0,
  onFrequencyClick,
}: SpectrumChartProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const animationRef = useRef<number>(0);
  const [view, setView] = useState<ViewState>({
    xOffset: 0,
    xScale: 1,
    yOffset: 0,
    yScale: 1,
  });
  const [isDragging, setIsDragging] = useState(false);
  const dragStartRef = useRef({ x: 0, y: 0, viewX: 0, viewY: 0 });

  const formatFreq = useCallback((freq: number): string => {
    if (freq >= 1e9) return `${(freq / 1e9).toFixed(2)} GHz`;
    if (freq >= 1e6) return `${(freq / 1e6).toFixed(2)} MHz`;
    if (freq >= 1e3) return `${(freq / 1e3).toFixed(2)} kHz`;
    return `${freq.toFixed(0)} Hz`;
  }, []);

  const freqToX = useCallback((freq: number, width: number, data: SpectrumData) => {
    const startFreq = data.centerFreq - data.sampleRate / 2;
    const endFreq = data.centerFreq + data.sampleRate / 2;
    const normalized = (freq - startFreq) / (endFreq - startFreq);
    return normalized * width;
  }, []);

  const dbToY = useCallback((db: number, height: number) => {
    const normalized = (db - minDb) / (maxDb - minDb);
    return height * (1 - normalized);
  }, [minDb, maxDb]);

  const drawGrid = useCallback((ctx: CanvasRenderingContext2D, width: number, height: number, data: SpectrumData) => {
    const padding = { left: 60, right: 20, top: 20, bottom: 40 };
    const chartWidth = width - padding.left - padding.right;
    const chartHeight = height - padding.top - padding.bottom;

    ctx.strokeStyle = 'rgba(255, 255, 255, 0.1)';
    ctx.lineWidth = 1;

    for (let db = minDb; db <= maxDb; db += 10) {
      const y = padding.top + dbToY(db, chartHeight);
      ctx.beginPath();
      ctx.moveTo(padding.left, y);
      ctx.lineTo(width - padding.right, y);
      ctx.stroke();

      ctx.fillStyle = 'rgba(255, 255, 255, 0.7)';
      ctx.font = '11px monospace';
      ctx.textAlign = 'right';
      ctx.textBaseline = 'middle';
      ctx.fillText(`${db} dB`, padding.left - 8, y);
    }

    const startFreq = data.centerFreq - data.sampleRate / 2;
    const endFreq = data.centerFreq + data.sampleRate / 2;
    const step = data.sampleRate / 8;

    for (let freq = startFreq; freq <= endFreq; freq += step) {
      const x = padding.left + freqToX(freq, chartWidth, data);
      ctx.beginPath();
      ctx.moveTo(x, padding.top);
      ctx.lineTo(x, height - padding.bottom);
      ctx.stroke();

      ctx.fillStyle = 'rgba(255, 255, 255, 0.7)';
      ctx.font = '11px monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'top';
      ctx.fillText(formatFreq(freq), x, height - padding.bottom + 8);
    }
  }, [minDb, maxDb, dbToY, freqToX, formatFreq]);

  const drawSpectrum = useCallback((ctx: CanvasRenderingContext2D, width: number, height: number, data: SpectrumData) => {
    const padding = { left: 60, right: 20, top: 20, bottom: 40 };
    const chartWidth = width - padding.left - padding.right;
    const chartHeight = height - padding.top - padding.bottom;

    const gradient = ctx.createLinearGradient(0, padding.top, 0, height - padding.bottom);
    gradient.addColorStop(0, 'rgba(0, 255, 136, 0.8)');
    gradient.addColorStop(0.5, 'rgba(0, 200, 255, 0.5)');
    gradient.addColorStop(1, 'rgba(0, 100, 255, 0.1)');

    ctx.beginPath();
    ctx.moveTo(padding.left, height - padding.bottom);

    for (let i = 0; i < data.powers.length; i++) {
      const x = padding.left + (i / data.powers.length) * chartWidth;
      const y = padding.top + dbToY(data.powers[i], chartHeight);
      if (i === 0) {
        ctx.lineTo(x, y);
      } else {
        ctx.lineTo(x, y);
      }
    }

    ctx.lineTo(padding.left + chartWidth, height - padding.bottom);
    ctx.closePath();
    ctx.fillStyle = gradient;
    ctx.fill();

    ctx.beginPath();
    ctx.strokeStyle = '#00ff88';
    ctx.lineWidth = 2;
    for (let i = 0; i < data.powers.length; i++) {
      const x = padding.left + (i / data.powers.length) * chartWidth;
      const y = padding.top + dbToY(data.powers[i], chartHeight);
      if (i === 0) {
        ctx.moveTo(x, y);
      } else {
        ctx.lineTo(x, y);
      }
    }
    ctx.stroke();
  }, [dbToY]);

  const drawMarkers = useCallback((ctx: CanvasRenderingContext2D, width: number, height: number, data: SpectrumData) => {
    const padding = { left: 60, right: 20, top: 20, bottom: 40 };
    const chartWidth = width - padding.left - padding.right;
    const chartHeight = height - padding.top - padding.bottom;

    const peakX = padding.left + freqToX(data.peakFreq, chartWidth, data);
    const peakY = padding.top + dbToY(data.peakPower, chartHeight);

    ctx.beginPath();
    ctx.arc(peakX, peakY, 6, 0, Math.PI * 2);
    ctx.fillStyle = '#ff4444';
    ctx.fill();
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 2;
    ctx.stroke();

    ctx.fillStyle = '#ff4444';
    ctx.font = 'bold 11px monospace';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'bottom';
    ctx.fillText(`Peak: ${formatFreq(data.peakFreq)} (${data.peakPower.toFixed(1)} dB)`, peakX + 10, peakY - 5);

    if (demodFreq !== undefined) {
      const demodX = padding.left + freqToX(demodFreq, chartWidth, data);
      ctx.beginPath();
      ctx.moveTo(demodX, padding.top);
      ctx.lineTo(demodX, height - padding.bottom);
      ctx.strokeStyle = '#ffaa00';
      ctx.lineWidth = 2;
      ctx.setLineDash([5, 5]);
      ctx.stroke();
      ctx.setLineDash([]);

      ctx.fillStyle = '#ffaa00';
      ctx.font = 'bold 11px monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'bottom';
      ctx.fillText(`Demod: ${formatFreq(demodFreq)}`, demodX, padding.top - 5);
    }
  }, [demodFreq, dbToY, freqToX, formatFreq]);

  const render = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas || !data) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    canvas.width = rect.width * dpr;
    canvas.height = rect.height * dpr;
    ctx.scale(dpr, dpr);

    ctx.fillStyle = '#0a0a0f';
    ctx.fillRect(0, 0, rect.width, rect.height);

    drawGrid(ctx, rect.width, rect.height, data);
    drawSpectrum(ctx, rect.width, rect.height, data);
    drawMarkers(ctx, rect.width, rect.height, data);
  }, [data, drawGrid, drawSpectrum, drawMarkers]);

  useEffect(() => {
    const animate = () => {
      render();
      animationRef.current = requestAnimationFrame(animate);
    };
    animationRef.current = requestAnimationFrame(animate);
    return () => cancelAnimationFrame(animationRef.current);
  }, [render]);

  const handleWheel = useCallback((e: React.WheelEvent) => {
    e.preventDefault();
    const scaleFactor = e.deltaY > 0 ? 0.9 : 1.1;
    setView(prev => ({
      ...prev,
      xScale: Math.max(0.5, Math.min(10, prev.xScale * scaleFactor)),
      yScale: Math.max(0.5, Math.min(5, prev.yScale * scaleFactor)),
    }));
  }, []);

  const handleMouseDown = useCallback((e: React.MouseEvent) => {
    setIsDragging(true);
    dragStartRef.current = {
      x: e.clientX,
      y: e.clientY,
      viewX: view.xOffset,
      viewY: view.yOffset,
    };
  }, [view.xOffset, view.yOffset]);

  const handleMouseMove = useCallback((e: React.MouseEvent) => {
    if (!isDragging) return;
    setView(prev => ({
      ...prev,
      xOffset: dragStartRef.current.viewX + (e.clientX - dragStartRef.current.x),
      yOffset: dragStartRef.current.viewY + (e.clientY - dragStartRef.current.y),
    }));
  }, [isDragging]);

  const handleMouseUp = useCallback(() => {
    setIsDragging(false);
  }, []);

  const handleClick = useCallback((e: React.MouseEvent) => {
    if (!data || !onFrequencyClick) return;
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const padding = { left: 60, right: 20, bottom: 40 };
    const chartWidth = rect.width - padding.left - padding.right;
    const x = e.clientX - rect.left - padding.left;

    if (x >= 0 && x <= chartWidth) {
      const startFreq = data.centerFreq - data.sampleRate / 2;
      const freq = startFreq + (x / chartWidth) * data.sampleRate;
      onFrequencyClick(freq);
    }
  }, [data, onFrequencyClick]);

  return (
    <div ref={containerRef} className="relative w-full h-full min-h-[300px] bg-[#0a0a0f] rounded-lg overflow-hidden">
      <canvas
        ref={canvasRef}
        className="w-full h-full cursor-crosshair"
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        onClick={handleClick}
      />
      <div className="absolute top-2 right-2 text-xs text-white/50 font-mono">
        {data && `Center: ${formatFreq(data.centerFreq)} | Span: ${formatFreq(data.sampleRate)}`}
      </div>
    </div>
  );
}
