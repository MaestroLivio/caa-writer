// Impedisce il ridimensionamento della pagina dal browser.
//
// La UI ha una propria scala tipografica (`--ui-scale`) e il foglio ha misure
// in millimetri: lo zoom del browser deformerebbe il documento e i pittogrammi.
// Vengono bloccati lo zoom con Ctrl/⌘ + rotella, le scorciatoie Ctrl/⌘ + +/-/0,
// i gesti di pinch di Safari e il pinch a due dita su touch.

const ZOOM_KEYS = new Set(["+", "-", "=", "_", "0"]);

function blockWheel(event: WheelEvent): void {
  if (!event.ctrlKey && !event.metaKey) return;
  event.preventDefault();
}

function blockKeyboardZoom(event: KeyboardEvent): void {
  if (!event.ctrlKey && !event.metaKey) return;
  if (ZOOM_KEYS.has(event.key)) event.preventDefault();
}

function blockGesture(event: Event): void {
  event.preventDefault();
}

function blockPinch(event: TouchEvent): void {
  if (event.touches.length > 1) event.preventDefault();
}

export function installNoZoom(): void {
  if (typeof window === "undefined") return;
  // `passive: false` è obbligatorio: con il listener passivo il browser ignora
  // `preventDefault` e lo zoom avverrebbe comunque.
  window.addEventListener("wheel", blockWheel, { passive: false });
  window.addEventListener("keydown", blockKeyboardZoom, { passive: false });
  for (const name of ["gesturestart", "gesturechange", "gestureend"]) {
    window.addEventListener(name, blockGesture, { passive: false });
  }
  document.addEventListener("touchmove", blockPinch, { passive: false });
}
