// Browsers can only start WebAssembly from a script. This one starts the Rust
// client and the Zig water, and leaves everything else to them.
interface Ripple {
  memory: WebAssembly.Memory;
  width(): number;
  height(): number;
  frame(): number;
  step(): void;
  drop(x: number, y: number, force: number): void;
  level(x: number, y: number): number;
  tint(top: number, bottom: number, lit: number, dim: number): void;
}

const here = (name: string) => new URL(name + new URL(import.meta.url).search, import.meta.url);

async function water(canvas: HTMLCanvasElement): Promise<void> {
  const { instance } = await WebAssembly.instantiate(await (await fetch(here("ripple.wasm"))).arrayBuffer());
  const pool = instance.exports as unknown as Ripple;
  const [w, h] = [(canvas.width = pool.width()), (canvas.height = pool.height())];
  const ctx = canvas.getContext("2d")!;
  const draw = () => {
    pool.step();
    ctx.putImageData(new ImageData(new Uint8ClampedArray(pool.memory.buffer, pool.frame(), w * h * 4), w, h), 0, 0);
  };
  const theme = () => {
    const dark = document.documentElement.dataset.theme === "dark";
    if (dark) pool.tint(0x43262a, 0x8f4a60, 0xffdccf, 0x261214);
    else pool.tint(0xfbe3de, 0xf0bccb, 0xffffff, 0xb97a80);
    draw();
  };
  new MutationObserver(theme).observe(document.documentElement, { attributeFilter: ["data-theme"] });
  theme();
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;

  // The canvas covers its box, so part of the pond can lie outside it.
  const place = (x: number, y: number): [number, number] => {
    const [bw, bh] = [canvas.offsetWidth, canvas.offsetHeight];
    const scale = Math.max(bw / w, bh / h);
    return [(x - bw / 2) / scale + w / 2, (y - bh / 2) / scale + h / 2];
  };
  const pond = canvas.parentElement!;
  const touch = (force: number) => (e: PointerEvent) => {
    const r = canvas.getBoundingClientRect();
    pool.drop(...place(e.clientX - r.left, e.clientY - r.top), force);
  };
  pond.addEventListener("pointermove", touch(3));
  pond.addEventListener("pointerdown", touch(26));

  // The lilies ride the waves under them.
  const lilies = [...pond.querySelectorAll<HTMLElement>(".lily")].map((el) => ({ el, spot: [0, 0], rise: 0, lean: 0 }));
  const measure = () => {
    const r = canvas.getBoundingClientRect();
    for (const lily of lilies) {
      const box = lily.el.getBoundingClientRect();
      lily.spot = place(box.left + box.width / 2 - r.left, box.top + box.height / 2 - r.top);
    }
  };
  const float = () => {
    lilies.forEach((lily, i) => {
      const [x, y] = lily.spot;
      const calm = Math.sin(tick / 70 + i * 1.9);
      lily.rise += (pool.level(x, y) * 3 + calm * 3 - lily.rise) * 0.12;
      lily.lean += ((pool.level(x - 6, y) - pool.level(x + 6, y)) * 3 + calm * 2.5 - lily.lean) * 0.1;
      const keep = (n: number) => Math.max(-9, Math.min(9, n)).toFixed(2);
      lily.el.style.transform = `translateY(${keep(-lily.rise)}px) rotate(${keep(lily.lean)}deg)`;
    });
  };
  new ResizeObserver(measure).observe(canvas);
  let visible = false;
  let tick = 0;
  const loop = () => {
    if (!visible) return;
    if (tick++ % 90 === 0) pool.drop(8 + Math.random() * (w - 16), 8 + Math.random() * (h - 16), 14);
    draw();
    float();
    requestAnimationFrame(loop);
  };
  new IntersectionObserver(([entry]) => {
    const was = visible;
    visible = entry.isIntersecting;
    if (visible && !was) loop();
  }).observe(canvas);
}

// The page is complete without either part, so a failure is only worth a note.
// The script and its WebAssembly must be the same build, so both carry the version.
import(here("client.js").href)
  .then(({ default: start }) => start({ module_or_path: here("client_bg.wasm") }))
  .catch((e: unknown) => console.warn("client did not start", e));
const canvas = document.querySelector<HTMLCanvasElement>("#ripple");
if (canvas) water(canvas).catch((e: unknown) => console.warn("water did not start", e));
