// Regenerates the staff-call ring: a 5 s two-tone burst, 16 kHz mono PCM.
import { writeFileSync } from "node:fs";

const RATE = 16000;
const SAMPLES = RATE * 5;
const out = Buffer.alloc(44 + SAMPLES * 2);
out.write("RIFF", 0);
out.writeUInt32LE(36 + SAMPLES * 2, 4);
out.write("WAVEfmt ", 8);
out.writeUInt32LE(16, 16);
out.writeUInt16LE(1, 20);
out.writeUInt16LE(1, 22);
out.writeUInt32LE(RATE, 24);
out.writeUInt32LE(RATE * 2, 28);
out.writeUInt16LE(2, 32);
out.writeUInt16LE(16, 34);
out.write("data", 36);
out.writeUInt32LE(SAMPLES * 2, 40);

for (let i = 0; i < SAMPLES; i++) {
  const t = i / RATE;
  const p = t % 1.25; // 0.85 s ring, 0.4 s rest
  if (p >= 0.85) continue;
  const hz = Math.floor(p / 0.085) % 2 ? 1175 : 880;
  const envelope = Math.min(1, p / 0.01, (0.85 - p) / 0.02);
  const wave = Math.sin(2 * Math.PI * hz * p) + 0.35 * Math.sin(6 * Math.PI * hz * p);
  out.writeInt16LE(Math.round((wave / 1.35) * 0.95 * envelope * 32767), 44 + i * 2);
}
writeFileSync(new URL("../src-tauri/gen/android/app/src/main/res/raw/staff_call.wav", import.meta.url), out);
