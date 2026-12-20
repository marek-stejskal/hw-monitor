import { useRef, useEffect } from "react";
import type { MetricSnapshot } from "../types";

interface Props {
  metric: MetricSnapshot;
}

function drawSparkline(canvas: HTMLCanvasElement | null, values: number[]) {
  if (!canvas || values.length < 2) return;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);
  let mn = values[0], mx = values[0];
  for (const v of values) { if (v < mn) mn = v; if (v > mx) mx = v; }
  const range = (mx - mn) || 1;
  ctx.strokeStyle = "var(--accent)";
  ctx.lineWidth = 1.5;
  ctx.lineJoin = "round";
  ctx.beginPath();
  for (let i = 0; i < values.length; i++) {
    const x = i * (w / (values.length - 1));
    const y = h - 2 - ((values[i] - mn) / range) * (h - 4);
    if (i === 0) ctx.moveTo(x, y);
    else ctx.lineTo(x, y);
  }
  ctx.stroke();
}

export default function MetricTile({ metric }: Props) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  useEffect(() => { drawSparkline(canvasRef.current, metric.history); }, [metric.history]);
  const intervals = [1, 2, 5, 10, 30, 60];
  return (
    <div className="metric-tile">
      <div className="metric-header">
        <span className="metric-name">{metric.name}</span>
        {metric.error && <span className="metric-error">{metric.error}</span>}
      </div>
      <div className="metric-value">
        {metric.error ? <span className="error-text">chyba</span> : <>{metric.text}{metric.unit && <span className="metric-unit"> {metric.unit}</span>}</>}
      </div>
      <canvas ref={canvasRef} className="sparkline" width={300} height={30} />
      <div className="metric-footer">
        <span className="interval-label">Každých</span>
        <select className="interval-select" defaultValue={metric.interval}>
          {intervals.map((s) => (<option key={s} value={s}>{s} s</option>))}
        </select>
      </div>
    </div>
  );
}
