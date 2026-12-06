pub const SHELL_CSS: &str = r#"
:root {
  --bg-base: #09090b;
  --bg-card: #18181b;
  --bg-elevated: #1f1f23;
  --text-primary: #fafafa;
  --text-secondary: #d4d4d8;
  --text-muted: #a1a1aa;
  --border: rgba(63, 63, 70, 0.6);
  --primary: #2f6bf0;
  --on-primary: #ffffff;
  --radius-surface: 16px;
  --radius-control: 8px;
  color-scheme: dark;
}
* { box-sizing: border-box; }
html, body { height: 100%; }
body {
  margin: 0;
  background: var(--bg-base);
  color: var(--text-primary);
  font-family: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  font-size: 14px;
  line-height: 1.45;
  overflow: hidden;
}
button, input { font: inherit; }
.ig-root { display: flex; flex-direction: column; height: 100vh; }
.ig-header {
  display: flex; align-items: center; gap: 12px;
  min-height: 56px; padding: 0 14px;
  border-bottom: 1px solid var(--border);
  background: var(--bg-card);
  flex: 0 0 auto;
}
.ig-brand { display: flex; align-items: center; gap: 10px; min-width: 0; }
.ig-mark {
  display: inline-flex; align-items: center; justify-content: center;
  width: 32px; height: 32px; border-radius: 10px;
  background: var(--primary); color: var(--on-primary);
  font-weight: 700; letter-spacing: -0.02em; flex: 0 0 auto;
}
.ig-brand-text { display: flex; flex-direction: column; min-width: 0; }
.ig-app-name { font-weight: 600; font-size: 14px; white-space: nowrap; }
.ig-subtitle {
  font-size: 11px; color: var(--text-muted);
  max-width: 190px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.ig-actions { display: flex; align-items: center; gap: 6px; margin-left: auto; }
.ig-icon-btn {
  display: inline-flex; align-items: center; justify-content: center;
  gap: 7px; min-height: 36px; min-width: 36px; padding: 0 10px;
  border-radius: var(--radius-control);
  border: 1px solid transparent; background: transparent;
  color: var(--text-secondary); cursor: pointer;
  transition: background-color 120ms ease, color 120ms ease, border-color 120ms ease;
}
.ig-icon-btn:hover { background: var(--bg-elevated); color: var(--text-primary); }
.ig-icon-btn:focus-visible, .ig-btn:focus-visible, .ig-input:focus-visible {
  outline: 2px solid var(--primary); outline-offset: 2px;
}
.ig-icon-btn .ig-label { font-size: 12px; font-weight: 500; }
.ig-stage { position: relative; flex: 1 1 auto; min-height: 0; background: var(--bg-base); }
.ig-frame { display: block; width: 100%; height: 100%; border: 0; background: #fff; }
.ig-loading {
  position: absolute; inset: 0; z-index: 5;
  display: flex; align-items: center; justify-content: center; gap: 10px;
  background: var(--bg-base); color: var(--text-muted); font-size: 12px;
  flex-wrap: wrap; padding: 24px; text-align: center;
}
.ig-loading-hint { flex-basis: 100%; max-width: 320px; opacity: 0.8; }
.ig-empty {
  height: 100%; display: flex; flex-direction: column; align-items: center;
  justify-content: center; gap: 12px; padding: 24px; text-align: center;
  color: var(--text-secondary);
}
.ig-empty h2 { margin: 0; font-size: 18px; color: var(--text-primary); }
.ig-empty p { margin: 0; max-width: 360px; color: var(--text-muted); }
.ig-overlay {
  position: absolute; inset: 0; z-index: 20;
  background: rgba(0, 0, 0, 0.55);
  display: flex; justify-content: flex-end;
}
.ig-panel {
  width: min(440px, 100%); height: 100%; display: flex; flex-direction: column;
  background: var(--bg-base); border-left: 1px solid var(--border);
  box-shadow: -24px 0 60px rgba(0, 0, 0, 0.35);
  animation: ig-slide 160ms ease-out;
}
@keyframes ig-slide { from { transform: translateX(16px); opacity: 0.4; } to { transform: none; opacity: 1; } }
.ig-panel-head {
  display: flex; align-items: center; gap: 10px;
  padding: 14px 16px; border-bottom: 1px solid var(--border);
}
.ig-panel-head h2 { margin: 0; font-size: 16px; font-weight: 600; }
.ig-panel-body { padding: 16px; overflow-y: auto; display: flex; flex-direction: column; gap: 16px; }
.ig-section-label {
  font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em;
  color: var(--text-muted); font-weight: 600; margin: 0 0 8px;
}
.ig-card {
  border: 1px solid var(--border); border-radius: var(--radius-surface);
  background: var(--bg-card); padding: 12px 14px;
  display: flex; flex-direction: column; gap: 8px;
}
.ig-card.is-active { border-color: var(--primary); }
.ig-card-top { display: flex; align-items: center; gap: 8px; }
.ig-card-title { font-weight: 600; }
.ig-badge {
  font-size: 10px; font-weight: 700; letter-spacing: 0.04em; text-transform: uppercase;
  color: var(--on-primary); background: var(--primary);
  border-radius: 999px; padding: 2px 8px;
}
.ig-url { font-size: 11px; color: var(--text-muted); word-break: break-all; }
.ig-row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.ig-btn {
  display: inline-flex; align-items: center; justify-content: center; gap: 7px;
  min-height: 36px; padding: 0 14px; border-radius: var(--radius-control);
  border: 1px solid var(--border); background: var(--bg-elevated);
  color: var(--text-primary); cursor: pointer; font-weight: 500;
  transition: background-color 120ms ease, border-color 120ms ease, opacity 120ms ease;
}
.ig-btn:hover { border-color: var(--text-muted); }
.ig-btn.primary { background: var(--primary); border-color: var(--primary); color: var(--on-primary); }
.ig-btn.primary:hover { filter: brightness(1.08); }
.ig-btn.ghost { background: transparent; }
.ig-btn.danger { color: #f87171; border-color: rgba(248, 113, 113, 0.35); background: transparent; }
.ig-btn:disabled { opacity: 0.5; cursor: not-allowed; }
.ig-input {
  width: 100%; min-height: 40px; padding: 0 12px;
  border-radius: var(--radius-control); border: 1px solid var(--border);
  background: var(--bg-card); color: var(--text-primary);
}
.ig-input::placeholder { color: var(--text-muted); }
.ig-hint { font-size: 12px; color: var(--text-muted); margin: 0; }
.ig-error { font-size: 12px; color: #f87171; margin: 0; }
.ig-success { font-size: 12px; color: #4ade80; margin: 0; }
.ig-spinner {
  width: 14px; height: 14px; border-radius: 50%;
  border: 2px solid rgba(255, 255, 255, 0.35); border-top-color: currentColor;
  animation: ig-spin 700ms linear infinite;
}
@keyframes ig-spin { to { transform: rotate(360deg); } }
.ig-list { display: flex; flex-direction: column; gap: 10px; }
.ig-kv { display: flex; justify-content: space-between; gap: 12px; font-size: 12px; }
.ig-kv span:first-child { color: var(--text-muted); }
.ig-kv span:last-child { text-align: right; word-break: break-all; }
.ig-switch {
  position: relative; width: 44px; height: 26px; border-radius: 999px;
  border: 1px solid var(--border); background: var(--bg-elevated); cursor: pointer;
  flex: 0 0 auto;
}
.ig-switch::after {
  content: ""; position: absolute; top: 3px; left: 3px; width: 18px; height: 18px;
  border-radius: 50%; background: var(--text-secondary); transition: transform 120ms ease;
}
.ig-switch.on { background: var(--primary); border-color: var(--primary); }
.ig-switch.on::after { transform: translateX(18px); background: var(--on-primary); }
.ig-toggle-row {
  display: flex; align-items: center; justify-content: space-between; gap: 14px;
  border: 1px solid var(--border); border-radius: var(--radius-surface);
  background: var(--bg-card); padding: 12px 14px;
}
.ig-toggle-row strong { display: block; font-size: 13px; }
.ig-toggle-row span { display: block; font-size: 11px; color: var(--text-muted); }
@media (max-width: 640px) {
  .ig-icon-btn .ig-label { display: none; }
  .ig-panel { border-left: 0; }
}
@media (prefers-reduced-motion: reduce) {
  .ig-panel { animation: none; }
  .ig-spinner { animation: none; }
  .ig-switch::after { transition: none; }
}
"#;
