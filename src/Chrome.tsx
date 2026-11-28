// Windows shown while recording. Both are excluded from capture by Rust,
// so they never appear in the video.
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { emitTo, listen } from "@tauri-apps/api/event";
import { IconGrip, IconRestore, IconStop } from "./icons";
import "./Chrome.css";

export interface RecBarConfig {
  startedAt: number; // ms since epoch
  area: { width: number; height: number };
}

export function timecode(ms: number) {
  const s = Math.max(0, Math.floor(ms / 1000));
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(Math.floor(s / 3600))}:${pad(Math.floor(s / 60) % 60)}:${pad(s % 60)}`;
}

export function RecBar({ cfg: initial }: { cfg: RecBarConfig }) {
  const [cfg, setCfg] = useState(initial);
  const [now, setNow] = useState(Date.now());
  const [stopping, setStopping] = useState(false);

  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 250);
    // The bar is created once at launch and reused: each recording sends its start time.
    const un = listen<RecBarConfig>("recbar-start", (e) => {
      setCfg(e.payload);
      setNow(Date.now());
      setStopping(false);
    });
    return () => {
      clearInterval(id);
      un.then((f) => f());
    };
  }, []);

  const counting = now < cfg.startedAt;

  function stop() {
    setStopping(true);
    emitTo("main", "recbar", "stop");
  }

  return (
    <div className="recbar" data-tauri-drag-region>
      <span className="recbar-grip" data-tauri-drag-region title="Drag to move">
        <IconGrip size={16} />
      </span>
      {counting ? (
        <span className="recbar-sign armed" data-tauri-drag-region>
          <span className="recbar-onair" data-tauri-drag-region>STARTS IN</span>
          <span className="recbar-time tnum" data-tauri-drag-region>{secondsLeft(cfg.startedAt, now)}</span>
        </span>
      ) : (
        <span className="recbar-sign" data-tauri-drag-region>
          <span className="recbar-onair" data-tauri-drag-region>ON AIR</span>
          <span className="recbar-time tnum" data-tauri-drag-region>{timecode(now - cfg.startedAt)}</span>
        </span>
      )}
      <span className="recbar-size tnum" data-tauri-drag-region>
        {cfg.area.width}×{cfg.area.height}
      </span>
      <button className="recbar-btn" title="Show QClipz" aria-label="Show QClipz" onClick={() => invoke("show_main")}>
        <IconRestore size={16} />
      </button>
      <button className="recbar-stop" onClick={stop} disabled={stopping}>
        <IconStop size={14} />
        {stopping ? (counting ? "Cancelling…" : "Saving…") : counting ? "Cancel" : "Stop"}
      </button>
    </div>
  );
}

// Whole seconds left until `endsAt`, counting 3, 2, 1.
export function secondsLeft(endsAt: number, now: number) {
  return Math.max(0, Math.ceil((endsAt - now) / 1000));
}

export interface CountdownConfig {
  endsAt: number; // ms since epoch
}

// Big pre-roll number over the area. Like the bar, it's created once and reused.
export function Countdown({ cfg: initial }: { cfg: CountdownConfig }) {
  const [endsAt, setEndsAt] = useState(initial.endsAt);
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 100);
    const un = listen<CountdownConfig>("countdown-start", (e) => {
      setEndsAt(e.payload.endsAt);
      setNow(Date.now());
    });
    return () => {
      clearInterval(id);
      un.then((f) => f());
    };
  }, []);

  const left = secondsLeft(endsAt, now);
  if (left === 0) return null;
  return (
    <div className="countdown" role="timer" aria-live="assertive">
      <span key={left} className="countdown-n tnum">{left}</span>
      <span className="countdown-sub">Recording starts</span>
    </div>
  );
}

export function Border() {
  return <div className="rec-border" />;
}
