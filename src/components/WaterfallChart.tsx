import { useEffect, useRef, useCallback, useState } from 'react';
import type { WaterfallLine, SpectrumData } from '@/hooks/useSpectrumData';

interface WaterfallChartProps {
  data: WaterfallLine[];
  spectrumData: SpectrumData | null;
  maxLines?: number;
  minDb?: number;
  maxDb?: number;
}

interface ColorStop {
  r: number;
  g: number;
  b: number;
}

const COLOR_MAP: ColorStop[] = [
  { r: 0, g: 0, b: 0 },
  { r: 0, g: 0, b: 80 },
  { r: 0, g: 0, b: 160 },
  { r: 0, g: 40, b: 200 },
  { r: 0, g: 120, b: 220 },
  { r: 0, g: 200, b: 180 },
  { r: 0, g: 255, b: 120 },
  { r: 80, g: 255, b: 60 },
  { r: 180, g: 255, b: 0 },
  { r: 255, g: 220, b: 0 },
  { r: 255, g: 140, b: 0 },
  { r: 255, g: 60, b: 0 },
  { r: 200, g: 0, b: 0 },
  { r: 120, g: 0, b: 0 },
  { r: 255, g: 255, b: 255 },
];

function createColorPalette(): Uint8ClampedArray {
  const palette = new Uint8ClampedArray(256 * 4);
  const stops = COLOR_MAP.length - 1;

  for (let i = 0; i < 256; i++) {
    const pos = (i / 255) * stops;
    const idx = Math.floor(pos);
    const frac = pos - idx;
    const nextIdx = Math.min(idx + 1, stops);

    const curr = COLOR_MAP[idx];
    const next = COLOR_MAP[nextIdx];

    palette[i * 4] = Math.round(curr.r + (next.r - curr.r) * frac);
    palette[i * 4 + 1] = Math.round(curr.g + (next.g - curr.g) * frac);
    palette[i * 4 + 2] = Math.round(curr.b + (next.b - curr.b) * frac);
    palette[i * 4 + 3] = 255;
  }

  return palette;
}

export default function WaterfallChart({
  data,
  spectrumData,
  maxLines = 1024,
  minDb = -100,
  maxDb = 0,
}: WaterfallChartProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const colorBarRef = useRef<HTMLCanvasElement>(null);
  const imageDataRef = useRef<ImageData | null>(null);
  const paletteRef = useRef<Uint8ClampedArray | null>(null);
  const animationRef = useRef<number>(0);
  const [colorPalette] = useState<Uint8ClampedArray>(() => createColorPalette());

  useEffect(() => {
    paletteRef.current = colorPalette;
  }, [colorPalette]);

  const formatFreq = useCallback((freq: number): string => {
    if (freq >= 1e9) return `${(freq / 1e9).toFixed(2)} GHz`;
    if (freq >= 1e6) return `${(freq / 1e6).toFixed(2)} MHz`;
    if (freq >= 1e3) return `${(freq / 1e3).toFixed(2)} kHz`;
    return `${freq.toFixed(0)} Hz`;
  }, []);

  const formatTime = useCallback((timestamp: number): string => {
    const date = new Date(timestamp);
    return date.toLocaleTimeString('zh-CN', {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hour12: false,
    });
  }, []);

  const drawColorBar = useCallback(() => {
    const canvas = colorBarRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx || !paletteRef.current) return;

    const width = canvas.width;
    const height = canvas.height;

    for (let y = 0; y < height; y++) {
      const idx = Math.floor(((height - 1 - y) / (height - 1)) * 255);
      const r = paletteRef.current[idx * 4];
      const g = paletteRef.current[idx * 4 + 1];
      const b = paletteRef.current[idx * 4 + 2];
      ctx.fillStyle = `rgb(${r}, ${g}, ${b})`;
      ctx.fillRect(0, y, width, 1);
    }

    ctx.fillStyle = 'rgba(255, 255, 255, 0.8)';
    ctx.font = '10px monospace';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'top';
    ctx.fillText(`${maxDb} dB`, 4, 2);
    ctx.textBaseline = 'bottom';
    ctx.fillText(`${minDb} dB`, 4, height - 2);
  }, [minDb, maxDb]);

  const drawFrequencyAxis = useCallback((ctx: CanvasRenderingContext2D, width: number, height: number, data: SpectrumData) => {
    const padding = { left: 60, right: 80, bottom: 30 };
    const chartWidth = width - padding.left - padding.right;

    const startFreq = data.centerFreq - data.sampleRate / 2;
    const endFreq = data.centerFreq + data.sampleRate / 2;
    const step = data.sampleRate / 8;

    ctx.fillStyle = 'rgba(255, 255, 255, 0.7)';
    ctx.font = '11px monospace';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'top';

    for (let freq = startFreq; freq <= endFreq; freq += step) {
      const x = padding.left + ((freq - startFreq) / (endFreq - startFreq)) * chartWidth;
      ctx.beginPath();
      ctx.moveTo(x, height - padding.bottom);
      ctx.lineTo(x, height - padding.bottom + 5);
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.3)';
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.fillText(formatFreq(freq), x, height - padding.bottom + 8);
    }
  }, [formatFreq]);

  const drawTimeAxis = useCallback((ctx: CanvasRenderingContext2D, _width: number, height: number, lines: WaterfallLine[]) => {
    const padding = { left: 60, right: 80, top: 20, bottom: 30 };
    const chartHeight = height - padding.top - padding.bottom;

    if (lines.length === 0) return;

    const timeStep = Math.max(1, Math.floor(lines.length / 8));
    ctx.fillStyle = 'rgba(255, 255, 255, 0.7)';
    ctx.font = '11px monospace';
    ctx.textAlign = 'right';
    ctx.textBaseline = 'middle';

    for (let i = 0; i < lines.length; i += timeStep) {
      const y = padding.top + (i / maxLines) * chartHeight;
      ctx.beginPath();
      ctx.moveTo(padding.left - 5, y);
      ctx.lineTo(padding.left, y);
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.3)';
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.fillText(formatTime(lines[i].timestamp), padding.left - 8, y);
    }
  }, [formatTime, maxLines]);

  const renderWaterfall = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx || !paletteRef.current) return;

    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    canvas.width = rect.width * dpr;
    canvas.height = rect.height * dpr;
    ctx.scale(dpr, dpr);

    const padding = { left: 60, right: 80, top: 20, bottom: 30 };
    const chartWidth = rect.width - padding.left - padding.right;
    const chartHeight = rect.height - padding.top - padding.bottom;

    ctx.fillStyle = '#0a0a0f';
    ctx.fillRect(0, 0, rect.width, rect.height);

    if (data.length === 0) return;

    const binCount = data[0].powers.length;
    const imgWidth = binCount;
    const imgHeight = Math.min(data.length, maxLines);

    if (!imageDataRef.current ||
        imageDataRef.current.width !== imgWidth ||
        imageDataRef.current.height !== imgHeight) {
      imageDataRef.current = ctx.createImageData(imgWidth, imgHeight);
    }

    const imgData = imageDataRef.current;
    const pixels = imgData.data;

    for (let y = 0; y < imgHeight; y++) {
      const line = data[y];
      if (!line) continue;

      for (let x = 0; x < binCount; x++) {
        const colorIdx = line.powers[x] || 0;
        const pixelIdx = (y * binCount + x) * 4;
        pixels[pixelIdx] = paletteRef.current[colorIdx * 4];
        pixels[pixelIdx + 1] = paletteRef.current[colorIdx * 4 + 1];
        pixels[pixelIdx + 2] = paletteRef.current[colorIdx * 4 + 2];
        pixels[pixelIdx + 3] = 255;
      }
    }

    const tempCanvas = document.createElement('canvas');
    tempCanvas.width = imgWidth;
    tempCanvas.height = imgHeight;
    const tempCtx = tempCanvas.getContext('2d');
    if (tempCtx) {
      tempCtx.putImageData(imgData, 0, 0);
      ctx.imageSmoothingEnabled = true;
      ctx.imageSmoothingQuality = 'high';
      ctx.drawImage(
        tempCanvas,
        padding.left,
        padding.top,
        chartWidth,
        chartHeight
      );
    }

    ctx.strokeStyle = 'rgba(255, 255, 255, 0.3)';
    ctx.lineWidth = 1;
    ctx.strokeRect(padding.left, padding.top, chartWidth, chartHeight);

    if (spectrumData) {
      drawFrequencyAxis(ctx, rect.width, rect.height, spectrumData);
      drawTimeAxis(ctx, rect.width, rect.height, data);
    }
  }, [data, spectrumData, maxLines, drawFrequencyAxis, drawTimeAxis]);

  useEffect(() => {
    drawColorBar();
  }, [drawColorBar]);

  useEffect(() => {
    const animate = () => {
      renderWaterfall();
      animationRef.current = requestAnimationFrame(animate);
    };
    animationRef.current = requestAnimationFrame(animate);
    return () => cancelAnimationFrame(animationRef.current);
  }, [renderWaterfall]);

  return (
    <div className="relative w-full h-full min-h-[300px] bg-[#0a0a0f] rounded-lg overflow-hidden">
      <canvas
        ref={canvasRef}
        className="w-full h-full"
      />
      <div className="absolute top-20 right-2 flex flex-col items-center">
        <div className="text-[10px] text-white/50 font-mono mb-1">dB</div>
        <canvas
          ref={colorBarRef}
          width={24}
          height={200}
          className="border border-white/20 rounded"
        />
      </div>
      <div className="absolute top-2 left-2 text-xs text-white/50 font-mono">
        {spectrumData && `Center: ${formatFreq(spectrumData.centerFreq)} | Lines: ${data.length}/${maxLines}`}
      </div>
    </div>
  );
}
