/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        'sdr-bg': '#0f172a',
        'sdr-surface': '#1e293b',
        'sdr-surface-light': '#334155',
        'sdr-primary': '#3b82f6',
        'sdr-primary-light': '#60a5fa',
        'sdr-accent': '#06b6d4',
        'sdr-success': '#10b981',
        'sdr-warning': '#f59e0b',
        'sdr-danger': '#ef4444',
        'sdr-text': '#f1f5f9',
        'sdr-text-muted': '#94a3b8',
      },
      fontFamily: {
        'mono': ['JetBrains Mono', 'Consolas', 'monospace'],
        'sans': ['Inter', 'system-ui', 'sans-serif'],
      },
      animation: {
        'pulse-slow': 'pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite',
        'blink': 'blink 1s step-end infinite',
      },
      keyframes: {
        blink: {
          '0%, 100%': { opacity: '1' },
          '50%': { opacity: '0' },
        },
      },
    },
  },
  plugins: [],
}
