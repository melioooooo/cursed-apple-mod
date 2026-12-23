import type { CSSProperties, ReactNode } from "react";
import { FILES, RELEASES, REPO, ROOMS, dl, type Copy } from "./content";
import { shots, type Lang, type Shot, type ShotId } from "./shots";

// Rendered to static HTML at build time; the little that runs in the browser is src/main.ts.

/** Each control leans by its own small angle, like in the app. */
const lean = (deg: number) => ({ "--a": `${deg}deg` }) as CSSProperties;

function Btn({ href, tone = "main", a, children, ...rest }: { href: string; tone?: "main" | "quiet"; a: number; children: ReactNode; "data-for"?: string }) {
  return <a className={`btn btn-${tone}`} href={href} style={lean(a)} {...rest}><span>{children}</span></a>;
}

/** A capture, or its tighter crop on a phone. `sizes`: how wide the page shows it. */
function Cap({ id, root, lang, sizes, first }: { id: ShotId; root: string; lang: Lang; sizes: string; first?: boolean }) {
  const { w, size, m, alt }: Shot = shots[id];
  const set = (name: string, widths: number[]) => widths.map((x) => `${root}shots/${name}-${lang}-${x}.avif ${x}w`).join(", ");
  return (
    <picture className={`cap cap-${id}`}>
      <source media={PHONE} type="image/avif" srcSet={set(`${id}-m`, m.w)} sizes="92vw" width={m.size[0]} height={m.size[1]} />
      <source media={PHONE} srcSet={`${root}shots/${id}-m-${lang}-${m.w[0]}.webp`} width={m.size[0]} height={m.size[1]} />
      <source type="image/avif" srcSet={set(id, w)} sizes={sizes} />
      <img src={`${root}shots/${id}-${lang}-${w[0]}.webp`} width={size[0]} height={size[1]} alt={alt[lang]} loading={first ? undefined : "lazy"} decoding="async" />
    </picture>
  );
}

const PHONE = "(max-width: 599px)";
/** How wide a picture that fills the window is drawn: a scene covers the box, a joint is never under 62rem. */
/** So many rem of the page, for `sizes`, where a rem is always 16px: the page's grows with the window (styles.css, `html`). */
const rem = (n: number) => `${(n * 0.35).toFixed(1)}vw + ${Math.round(n * 11.6)}px`;
const SCENE = "(max-width: 959px) 1280px, max(102vw, 182vh)", JOINT = "max(100vw, 62rem)";
const OURS = [1080, 1920, 2560, 3840], MATTER = [1280, 1920, 2560, 3840], VALVE = [1280, 1920];
/** The painted pictures: their widths in AVIF, the one a phone gets, the one kept in WebP for old browsers, their size. */
const PICS: Record<string, [widths: number[], phone: number, old: number, w: number, h: number]> = {
  "city-sky": [[1280, 2560], 1280, 1280, 2560, 1440], "city-far": [OURS, 1920, 1920, 1920, 1080], "city-near": [OURS, 1920, 1920, 1920, 1080],
  "city-edge": [OURS, 1920, 1920, 1920, 900], roofs: [OURS, 1920, 1920, 1920, 1080],
  "roofs-near": [[1280, 2560], 1280, 1280, 640, 640], "roofs-close": [[1656, 3312], 1656, 1656, 276, 330],
  moon: [[900, 1800], 900, 900, 900, 900], truss: [[960, 1920], 960, 960, 1920, 480], lamps: [[960, 1920], 960, 960, 1920, 200], "lamps-roof": [[960, 1920], 960, 960, 1920, 200],
  balcony: [MATTER, 1280, 1280, 1920, 420], arch: [MATTER, 1280, 1280, 1920, 1200], ledge: [MATTER, 1280, 1280, 1920, 170], earth: [MATTER, 1280, 1280, 1920, 1800],
  awning: [[1296, 2592], 1296, 1296, 1920, 330], counter: [[1296, 2592], 1296, 1296, 1920, 300],
  flat: [[480, 960], 480, 480, 400, 640], "flat-lit": [[480, 960], 480, 480, 400, 640],
  fire: [[800, 1600, 3200], 1600, 1600, 1600, 640], door: [OURS, 1920, 1920, 1920, 1080], "door-near": [[1280, 2560, 3840], 1280, 1280, 800, 700],
  top: [VALVE, 1920, 1280, 1920, 1080], alley: [VALVE, 1920, 1280, 1920, 1080], hall: [VALVE, 1920, 1280, 1920, 1080], foundry: [VALVE, 1920, 1280, 1920, 1080],
  room: [[660], 660, 660, 660, 1054],
  ...Object.fromEntries([600, 640, 636, 650, 585, 625].map((w, i) => [`hero-${i}`, [[320, w], 320, 320, w, 1240]])),
};

function Pic({ is, root, sizes, className, first }: { is: string; root: string; sizes: string; className?: string; first?: boolean }) {
  const [widths, phone, old, w, h] = PICS[is];
  const file = (x: number, type = "avif") => `${root}decor/${is}-${x}.${type}`;
  return (
    <picture>
      <source media={PHONE} type="image/avif" srcSet={file(phone)} />
      <source type="image/avif" srcSet={widths.map((x) => `${file(x)} ${x}w`).join(", ")} sizes={sizes} />
      <img className={className} src={file(old, "webp")} width={w} height={h} alt="" decoding="async" {...(first ? { fetchPriority: "high" as const } : { loading: "lazy" as const })} />
    </picture>
  );
}

function Mark() {
  return <><span className="brand-sym" aria-hidden="true" /><span className="brand-word" aria-hidden="true" /></>;
}

/** The page's own switch for movement: the system's setting is only its starting position. */
function Motion() {
  return <button type="button" className="motion js-only" aria-pressed="false" data-motion-switch><span>Animations</span><i className="sw" aria-hidden="true" /></button>;
}

function Nav({ c, root }: { c: Copy; root: string }) {
  // From fr/ the English page is one level up; from the English page, fr/ is below.
  const href = (l: Lang) => (l === c.lang ? "#top" : l === "en" ? root : `${root}fr/`);
  return (
    <div className="nav">
      <div className="wrap nav-in">
        <a className="brand" href="#top" aria-label="Cursed Apple’s Mods"><Mark /></a>
        <nav aria-label={c.nav.label} className="nav-links">
          <a href="#features">{c.nav.features}</a>
          <a href="#install">{c.nav.install}</a>
          <a href="#faq">{c.nav.faq}</a>
        </nav>
        <div className="lang" role="group" aria-label={c.nav.langLabel}>
          {(["en", "fr"] as const).map((l) => (
            <a key={l} href={href(l)} hrefLang={l} lang={l} data-lang={l} aria-current={c.lang === l ? "true" : undefined}>{l.toUpperCase()}</a>
          ))}
        </div>
        <Motion />
        <Btn href="#install" tone="quiet" a={1.6}>{c.nav.download}</Btn>
      </div>
    </div>
  );
}

function Downloads({ c }: { c: Copy }) {
  return (
    <div className="row dl">
      <Btn href={dl(FILES.windows.installer)} a={-1.6} data-for="windows">{c.dlWindows}</Btn>
      <Btn href={dl(FILES.linux.installer)} a={1.3} data-for="linux">{c.dlLinux}</Btn>
    </div>
  );
}

/** On a phone, instead of the downloads: hand the link over to whatever the visitor uses to reach their PC (src/main.ts). */
function Share({ c, a }: { c: Copy; a: number }) {
  return <button type="button" className="btn share js-only" style={lean(a)} data-share={c.share.copied}><span aria-live="polite">{c.share.send}</span></button>;
}

/** Painted matter that goes by in front of the cut between two scenes (scripts/city.py, scripts/matter.py). */
function Joint({ is, root, still }: { is: string; root: string; still?: boolean }) {
  return <Pic is={is} root={root} sizes={JOINT} className={`joint ${is}${still ? " still" : ""}`} />;
}

/** One depth of a scene. `z`: how much closer it comes while scrolling, `d`: how many pixels it follows the pointer (src/life.ts). */
function Layer({ name, root, first, z, d, sizes = SCENE, children }: { name?: string; root: string; first?: boolean; z: number; d: number; sizes?: string; children?: ReactNode }) {
  return (
    <div className="layer" data-z={z} data-d={d}>
      {name && <Pic is={name} root={root} sizes={sizes} first={first} />}
      {children}
    </div>
  );
}

/** A storey: its scene fills the window and stays while the storey's papers slide over it, then while the next storey takes
    its place: under a joint that goes by (`top`), or by a camera move (`data-turn`, src/life.ts). */
function Place({ is, scene, top, turn, children, ...rest }: { is: string; scene: ReactNode; top?: ReactNode; turn?: string; children: ReactNode; "aria-labelledby"?: string }) {
  const Tag = rest["aria-labelledby"] ? "section" : "div";
  return (
    <Tag className={`place ${is}`} data-turn={turn} {...rest}>
      <div className="scene" aria-hidden="true" data-live>{scene}</div>
      {top}
      {children}
    </Tag>
  );
}

/** A title on its paper tag, its words on a dark plate: readable whatever is behind. */
function Label({ at, id, title, a, children }: { at: string; id: string; title: string; a: number; children: ReactNode }) {
  return <div className="label" id={at}><h2 className="tag" id={id} style={lean(a)}>{title}</h2><div className="plate">{children}</div></div>;
}

/** The panorama: the moon and its apple, the city, and the app itself on a billboard. */
function Hero({ c, root }: { c: Copy; root: string }) {
  const h = c.hero;
  return (
    <header className="hero" id="top">
      <div className="hero-in">
        <div className="scene" data-live>
          <Layer name="city-sky" root={root} z={0} d={-3} first />
          <div className="moon" data-z={0.02} data-d={-5}><Pic is="moon" root={root} sizes="min(34vw, 24rem)" first /><i /></div>
          <Layer name="city-far" root={root} z={0.05} d={4} first />
          <Layer name="city-near" root={root} z={0.12} d={8} first />
          <div className="sign" data-z={0.14} data-d={11}>
            <Pic is="truss" root={root} sizes="(max-width: 959px) 92vw, 44rem" className="truss" />
            <div className="panel"><Cap id="hero" root={root} lang={c.lang} sizes={`(max-width: 959px) 88vw, min(44vw, ${rem(40)})`} first /></div>
            <Pic is="lamps" root={root} sizes="(max-width: 959px) 92vw, 44rem" className="lamps" />
          </div>
        </div>
        <div className="wrap">
          <h1>{h.title}</h1>
          <p className="lede">{h.lede}</p>
          <Downloads c={c} />
          <p className="phone-only small">{h.phone}</p>
          <Share c={c} a={-1.6} />
          <div className="hero-motion"><Motion /><span>{c.nav.motionOff}</span></div>
        </div>
        <div className="wrap hero-foot">
          <p className="small">{h.early}<span className="mac-only"> {h.noMac}</span></p>
          <p className="small"><a href={RELEASES}>{h.releases}</a><a href={`${REPO}/issues`}>{c.footer.issues}</a></p>
        </div>
      </div>
    </header>
  );
}

/** On the roofs: My mods on a billboard. One window is lit, the page goes in through it: the same painting is there three times,
    each closer and sharper (`lod`, scripts/city.py). */
function Roof({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="roof" aria-labelledby="h-mods" top={<Joint is="city-edge" root={root} />} scene={
      <div className="cam">
        <Layer root={root} z={0} d={-8}>
          <i className="pane" />
          <Pic is="roofs" root={root} sizes={SCENE} className="lod lod-1" />
          <Pic is="roofs-near" root={root} sizes="max(68vw, 122vh)" className="lod lod-2" />
          <Pic is="roofs-close" root={root} sizes="max(112vw, 183vh)" className="lod lod-3" />
        </Layer>
      </div>
    }>
      <div className="over wrap">
        <Label at="features" id="h-mods" title={c.mods.title} a={-1.6}><p>{c.mods.text}</p></Label>
        <div className="sign billboard">
          <Pic is="truss" root={root} sizes={BOARD} className="truss" />
          <div className="panel"><Cap id="mods" root={root} lang={c.lang} sizes={BOARD} /></div>
          <Pic is="lamps-roof" root={root} sizes={BOARD} className="lamps" />
        </div>
      </div>
    </Place>
  );
}

const BOARD = `(max-width: 1099px) 94vw, min(92vw, ${rem(74)})`;

/** Behind the lit window: the top floor, then the front of the building, where six windows are six real checkboxes. The switch is the
    light: off, whoever lives there has not moved out. CSS only, so they work without JS. */
function TopFloor({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="top-floor" turn="window" aria-labelledby="h-flip" top={<Joint is="ledge" root={root} still />} scene={
      <div className="cam"><Layer name="top" root={root} z={0.05} d={-8} /></div>
    }>
      <div className="over">
        <div className="wrap"><Label at="switches" id="h-flip" title={c.flip.title} a={1.4}><p>{c.flip.text}</p></Label></div>
        <div className="front">
          <Pic is="balcony" root={root} sizes={JOINT} className="balcony" />
          <fieldset className="floor wrap">
            <legend className="sr-only">{c.flip.legend}</legend>
            {ROOMS.map((r, i) => (
              <div className="flat" key={i} style={{ "--i": i, "--c": r.color, "--a": `${[-1.6, 1.1, -1.2, 1.5, -1.8, 1.2][i]}deg` } as CSSProperties}>
                <input type="checkbox" role="switch" id={`room-${i}`} defaultChecked={r.on} />
                <label htmlFor={`room-${i}`}>
                  <span className="window" aria-hidden="true">
                    <span className="who"><Pic is={`hero-${i}`} root={root} sizes={FLAT} /></span>
                    <Pic is="flat" root={root} sizes={FLAT} className="night" />
                    <Pic is="flat-lit" root={root} sizes={FLAT} className="lamp" />
                  </span>
                  <span className="name"><b>{r.name[c.lang]}</b><small>{r.kind[c.lang]}</small><i className="sw" aria-hidden="true" /></span>
                </label>
              </div>
            ))}
            <p className="count" aria-hidden="true">{c.flip.count}</p>
          </fieldset>
        </div>
      </div>
    </Place>
  );
}

const FLAT = "(max-width: 1139px) 30vw, 16rem";

/** Street level: down the front of the building and under its arch, the Store is a shop. */
function Street({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="street" aria-labelledby="h-store" top={<Joint is="arch" root={root} />} scene={
      <div className="cam"><Layer name="alley" root={root} z={0.05} d={-8} /></div>
    }>
      <div className="over wrap">
        <Label at="store" id="h-store" title={c.store.title} a={1.2}><p>{c.store.text}</p><p>{c.store.sensitive}</p></Label>
        <div className="shop">
          <Pic is="awning" root={root} sizes={BOARD} className="awning" />
          <div className="panel"><Cap id="store" root={root} lang={c.lang} sizes={`(max-width: 1099px) 88vw, min(80vw, ${rem(64)})`} /></div>
          <Pic is="counter" root={root} sizes={BOARD} className="counter" />
        </div>
      </div>
    </Place>
  );
}

/** Under the street: the ground and its pipes, the broken vault, the hall, then two posters and four notices. */
function Station({ c, root }: { c: Copy; root: string }) {
  const at = `(max-width: 899px) 90vw, min(54vw, ${rem(43)})`;
  return (
    <Place is="station" top={<Joint is="earth" root={root} />} scene={
      <div className="cam"><Layer name="hall" root={root} z={0.06} d={-8} /></div>
    }>
      <div className="over wrap posters" id="station">
        <section className="poster" aria-labelledby="h-home">
          <div><h2 className="tag" id="h-home" style={lean(-1.4)}>{c.home.title}</h2><p>{c.home.text}</p></div>
          <Cap id="home" root={root} lang={c.lang} sizes={at} />
        </section>
        <section className="poster" aria-labelledby="h-fps">
          <div><h2 className="tag" id="h-fps" style={lean(1)}>{c.fps.title}</h2><p>{c.fps.text}</p></div>
          <Cap id="fps" root={root} lang={c.lang} sizes={at} />
        </section>
        <ul className="notes">
          {c.notes.map((n, i) => <li key={n.name} style={lean([-1.4, 1, -0.8, 1.2][i])}><h3>{n.name}</h3><p>{n.text}</p></li>)}
        </ul>
        <p className="small captures">{c.captures}</p>
      </div>
    </Place>
  );
}

/** The basement, once the fire has eaten the hall: how to install, and the facts people check first. */
function Install({ c, root }: { c: Copy; root: string }) {
  const { win, linux, facts } = c.install;
  return (
    <Place is="machines" turn="fire" top={<Joint is="ledge" root={root} still />} scene={<>
      <div className="gate"><div className="cam"><Layer name="foundry" root={root} z={0.05} d={-8} /></div></div>
      <Pic is="fire" root={root} sizes={JOINT} className="fire" />
    </>}>
      <div className="over wrap">
      <section id="install" aria-labelledby="h-install">
        <h2 className="tag" id="h-install" style={lean(-1.8)}>{c.install.title}</h2>
        <p className="note">{c.install.early}</p>
        <div className="os">
          <details open data-os-panel="windows">
            <summary><h3>Windows</h3></summary>
            <div className="os-in">
              {win.lines.map((l) => <p key={l}>{l}</p>)}
              <div className="row">
                <Btn href={dl(FILES.windows.installer)} a={-1.2}>{win.get}</Btn>
                <a href={dl(FILES.windows.raw)}>{win.raw}</a>
              </div>
            </div>
          </details>
          <details open data-os-panel="linux">
            <summary><h3>Linux</h3></summary>
            <div className="os-in">
              {linux.lines.map((l) => <p key={l}>{l}</p>)}
              <pre tabIndex={0}><code id="linux-code">{linux.code}</code></pre>
              <div className="row">
                <Btn href={dl(FILES.linux.installer)} a={1.4}>{linux.get}</Btn>
                <button type="button" className="btn btn-quiet js-only" style={lean(-1.8)} data-copy="linux-code" data-done={linux.copied}><span>{linux.copy}</span></button>
                <span className="sr-only" role="status" />
                <a href={dl(FILES.linux.raw)}>{linux.raw}</a>
              </div>
            </div>
          </details>
        </div>
        <details open className="fold">
          <summary>{c.install.factsTitle}</summary>
          <dl className="facts">
            {facts.map((x) => <div key={x.name}><dt>{x.name}</dt><dd>{x.text}</dd></div>)}
          </dl>
        </details>
      </section>
      <section className="faq" id="faq" aria-labelledby="h-faq">
        <h2 id="h-faq">{c.faq.title}</h2>
        <div className="lines">
          {c.faq.items.map((f) => <details key={f.q}><summary>{f.q}</summary><p>{f.a}</p></details>)}
        </div>
      </section>
      </div>
    </Place>
  );
}

/** The last stop: back out of the machine room through a doorway, its leaves shut on it, and open again on the apple's room.
    The scroll moves them, with their own weight (src/life.ts); reaching for a download pulls them further. */
function Door({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="door" turn="door" aria-labelledby="h-door" top={<Joint is="ledge" root={root} still />} scene={
      <div className="cam">
        <Layer root={root} z={0} d={0}>
          <div className="room-in"><Pic is="room" root={root} sizes="660px" className="room" /></div>
          <Pic is="door" root={root} sizes="(max-width: 959px) 1280px, max(150vw, 260vh)" className="lod lod-1" />
          <Pic is="door-near" root={root} sizes="(max-width: 959px) 1280px, max(150vw, 260vh)" className="lod lod-2" />
          <i className="spill" />
          <div className="entry"><span className="leaf l"><i /><b /></span><span className="leaf r"><i /><b /></span></div>
        </Layer>
      </div>
    }>
      <div className="over wrap words" id="door">
        <h2 id="h-door">{c.door.title}</h2>
        <div className="words-in">
          <Downloads c={c} />
          <p className="phone-only">{c.door.phone}</p>
          <Share c={c} a={1.4} />
        </div>
      </div>
    </Place>
  );
}

/** The lift, in the margin or, on a narrow window, along the bottom: a list of storeys to call it to, and its cage, to drag or to move with the arrows (src/lift.ts). */
const STOPS = ["top", "features", "switches", "store", "station", "install", "door"];
function Lift({ c }: { c: Copy }) {
  return (
    <div className="lift js-only" data-lift="">
      <nav aria-label={c.lift.label}>
        <ul>{STOPS.map((id, i) => <li key={id}><a href={`#${id}`}><span className="stop" style={lean([-1.6, 1.4, -1, 1.8, -1.4, 1.1, -1.8][i])}>{c.lift.stops[i]}</span></a></li>)}</ul>
      </nav>
      <div className="cage" role="slider" tabIndex={0} aria-orientation="vertical" aria-label={c.lift.cage} aria-valuemin={1} aria-valuemax={STOPS.length} aria-valuenow={1} aria-valuetext={c.lift.stops[0]}><i /></div>
    </div>
  );
}

function Footer({ c, root }: { c: Copy; root: string }) {
  const f = c.footer;
  return (
    <footer className="footer">
      <div className="wrap footer-in">
        <div className="brand" role="img" aria-label="Cursed Apple’s Mods"><Mark /></div>
        <ul className="row">
          <li><a href={REPO}>{f.github}</a></li>
          <li><a href={RELEASES}>{f.releases}</a></li>
          <li><a href={`${REPO}/blob/master/LICENSE`}>{f.license}</a></li>
          <li><a href={`${REPO}/issues`}>{f.issues}</a></li>
          <li><a href={`${root}fonts-licence.txt`}>{f.fonts}</a></li>
        </ul>
        <p className="small">{f.unofficial}</p>
        <p className="small">{f.images} <a href="https://store.steampowered.com/app/1422450/Deadlock/">{f.steam}</a>. {f.made}</p>
      </div>
    </footer>
  );
}

export function App({ copy: c, root }: { copy: Copy; root: string }) {
  return (
    <>
      <a className="skip" href="#main">{c.skip}</a>
      <Nav c={c} root={root} />
      <main id="main">
        <Hero c={c} root={root} />
        <Roof c={c} root={root} />
        <TopFloor c={c} root={root} />
        <Street c={c} root={root} />
        <Station c={c} root={root} />
        <Install c={c} root={root} />
        <Door c={c} root={root} />
      </main>
      <Lift c={c} />
      <Footer c={c} root={root} />
    </>
  );
}
