// The drawn joints between two storeys: roof line, cornice, archway, earth, floor beams. Ours, in the page's own colours:
// the official images have no picture of these, and they are what makes the way down one single trip.
import type { ReactNode } from "react";

function Band({ is, h, children }: { is: string; h: number; children: ReactNode }) {
  return <svg className={`band ${is}`} viewBox={`0 0 1600 ${h}`} aria-hidden="true" focusable="false">{children}</svg>;
}
const every = (n: number, step: number, draw: (x: number, i: number) => ReactNode) => Array.from({ length: n }, (_, i) => <g key={i}>{draw(i * step, i)}</g>);

export const Rooftops = () => (
  <Band is="rooftops" h={190}>
    <path d="M0 190V128h150v-22h58v22h96v-14h230v26h170V96h40v44h226v-20h260v14h120V84h34v50h216v56z" fill="var(--coal)" />
    {/* two water tanks and an aerial */}
    <path d="M356 40l44-32 44 32v8h-6v52h-76V48h-6zM368 100h6l-6 20h-6zM426 100h6l6 20h-6zM397 100h6v20h-6zM1236 60l36-26 36 26v7h-5v42h-62V67h-5zM1246 109h5l-5 26h-5zM1293 109h5l5 26h-5zM1080 30h4v100h-4zM1062 44h40v3h-40zM1068 58h28v3h-28z" fill="var(--coal)" />
    <path d="M0 128h150M304 114h230M930 120h260M1344 134h256" stroke="var(--smoke)" strokeWidth="2" fill="none" />
  </Band>
);

export const Cornice = () => (
  <Band is="cornice" h={74}>
    <path d="M0 14h1600v60H0z" fill="var(--coal)" />
    <path d="M0 14h1600v9H0z" fill="var(--smoke)" />
    <path d="M0 23h1600v7H0z" fill="var(--char)" />
    {every(41, 40, (x) => <path d={`M${x + 6} 34h22l-4 22h-14z`} fill="var(--ash)" />)}
  </Band>
);

/** The way out of the building: a wide flat arch, the street behind it. */
export const Archway = () => (
  <Band is="archway" h={250}>
    <path d="M0 0h1600v250h-50C1500 130 1190 66 800 66S100 130 50 250H0z" fill="var(--coal)" />
    <path d="M50 250C100 130 410 66 800 66s700 64 750 184" fill="none" stroke="var(--smoke)" strokeWidth="3" />
    <path d="M22 250C78 106 400 40 800 40s722 66 778 210" fill="none" stroke="var(--ash)" strokeWidth="2" />
    <path d="M772 28h56l-9 50h-38z" fill="var(--ash)" stroke="var(--smoke)" strokeWidth="2" />
  </Band>
);

/** Under the pavement: kerb, earth, pipes, then the vaults of the station. */
export const Earth = () => (
  <Band is="earth" h={520}>
    <path d="M0 0h1600v332H0z" fill="#17110d" />
    {every(9, 190, (x, i) => <path d={`M${x - 40} ${4 + (i % 2) * 4}h184l3 34h-190z`} fill={i % 3 ? "#5d4a38" : "#6b5641"} stroke="#17110d" strokeWidth="3" />)}
    <path d="M0 40h1600v52l-190 20-260-16-330 26-300-22-280 24L0 106z" fill="#3a291d" />
    <path d="M0 106l240 18 280-24 300 22 330-26 260 16 190-20v112l-240 22-310-30-280 34-330-20L160 238 0 218z" fill="#2a1d15" />
    <path d="M0 218l160 20 280-28 330 20 280-34 310 30 240-22v92H0z" fill="#1f1610" />
    {/* stones, bones, a root */}
    <path d="M220 150l34-12 22 16-14 20-36-4zM610 176l26-14 30 10-8 20-34 4zM1010 140l40-8 18 18-26 16-34-8zM1330 178l28-16 30 14-14 20-36 0zM420 262l22-10 20 12-10 14-26 0zM1180 250l30-12 24 14-16 18-32-4zM890 268l18-8 16 10-8 12-20 0z" fill="#4a3728" />
    <path d="M700 92c6 30-10 44 4 74s-8 40 2 60M704 130c18 10 30 8 42 26M702 170c-16 8-22 22-38 26" stroke="#4a3728" strokeWidth="5" fill="none" strokeLinecap="round" />
    <path d="M0 296h1600v26H0z" fill="var(--smoke)" /><path d="M0 300h1600v5H0z" fill="#5a5047" />
    {every(6, 300, (x) => <path d={`M${x + 60} 289h26v40h-26z`} fill="#4b443d" />)}
    <path d="M1240 40h20v256h-20z" fill="var(--smoke)" /><path d="M1244 40h4v256h-4z" fill="#5a5047" />
    <path d={`M0 330h1600v170${[...Array(4)].map((_, i) => `h-22C${1560 - i * 400} 400 ${1500 - i * 400} 372 ${1400 - i * 400} 372S${1240 - i * 400} 400 ${1222 - i * 400} 500h-22`).join("")}z`} fill="var(--coal)" />
    {every(4, 400, (x) => <path d={`M${x + 22} 500C${x + 40} 400 ${x + 100} 372 ${x + 200} 372s160 28 178 128`} fill="none" stroke="var(--smoke)" strokeWidth="4" />)}
  </Band>
);

/** The station's floor from below: beams, pipes, the lamps of the machine room. */
export const Beams = () => (
  <Band is="beams" h={300}>
    <path d="M0 0h1600v96H0z" fill="var(--coal)" />
    <path d="M0 96h1600v12H0zM0 160h1600v12H0z" fill="var(--smoke)" /><path d="M0 108h1600v52H0z" fill="var(--ash)" />
    {every(27, 60, (x) => <><circle cx={x + 20} cy={118} r="3.5" fill="#5a5047" /><circle cx={x + 20} cy={150} r="3.5" fill="#5a5047" /></>)}
    {every(4, 440, (x) => <path d={`M${x + 100} 96h54v76h-54z`} fill="var(--smoke)" />)}
    <path d="M0 34h1600v18H0z" fill="var(--ash)" /><path d="M0 37h1600v4H0z" fill="#5a5047" />
    <path d="M318 172h3v70h-3zM1278 172h3v46h-3z" fill="var(--smoke)" />
    <path d="M280 262q39-40 79 0zM1240 238q39-40 79 0z" fill="var(--ash)" stroke="var(--smoke)" strokeWidth="2" />
    <path d="M306 262h27l-5 12h-17zM1266 238h27l-5 12h-17z" fill="#ffe2a0" />
  </Band>
);
