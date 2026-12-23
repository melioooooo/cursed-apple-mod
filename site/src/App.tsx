import type { CSSProperties, ReactNode } from "react";
import { FILES, RELEASES, REPO, ROOMS, dl, type Copy } from "./content";
import { shots, type Lang, type Shot, type ShotId } from "./shots";

// Rendered to static HTML at build time; the little that runs in the browser is src/main.ts.

/** Each control leans by its own small angle, like in the app. */
const lean = (deg: number) => ({ "--a": `${deg}deg` }) as CSSProperties;

function Btn({ href, tone = "main", a, children, ...rest }: { href: string; tone?: "main" | "quiet"; a: number; children: ReactNode; "data-for"?: string }) {
  return <a className={`btn btn-${tone}`} href={href} style={lean(a)} {...rest}><span>{children}</span></a>;
}

/** A capture, or its tighter crop on a tablet and on a phone. */
function Cap({ id, root, lang }: { id: ShotId; root: string; lang: Lang }) {
  const { size, phone, tablet, alt }: Shot = shots[id];
  return (
    <picture className={`cap cap-${id}`}>
      <source media="(max-width: 639px)" srcSet={`${root}shots/${id}-m-${lang}.webp`} width={phone[0]} height={phone[1]} />
      {tablet && <source media="(max-width: 1023px)" srcSet={`${root}shots/${id}-t-${lang}.webp`} width={tablet[0]} height={tablet[1]} />}
      <img src={`${root}shots/${id}-${lang}.webp`} width={size[0]} height={size[1]} alt={alt[lang]} loading="lazy" decoding="async" />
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

/** Painted matter that goes by in front of the cut between two scenes (scripts/decor.py, scripts/matter.py). */
function Joint({ is, root, h, still }: { is: string; root: string; h: number; still?: boolean }) {
  return <img className={`joint ${is}${still ? " still" : ""}`} data-joint={still ? undefined : ""} src={`${root}decor/${is}-1920.webp`} srcSet={`${root}decor/${is}-960.webp 960w, ${root}decor/${is}-1920.webp 1920w`} sizes="max(100vw, 62rem)"
    width={1920} height={h} alt="" loading="lazy" decoding="async" />;
}

interface Depth { z: number; d: number; children?: ReactNode; ratio?: string }

/** One depth of a scene. `z`: how much closer it comes while scrolling, `d`: how many pixels it follows the pointer
    (src/life.ts). */
function Depth({ z, d, children, ratio = "1920 / 1080" }: Depth) {
  return (
    <div className="layer" data-z={z} data-d={d} style={{ "--ratio": ratio } as CSSProperties}>
      {children}
    </div>
  );
}

function Layer({ name, root, first, widths = [960, 1920], children, ...depth }: Depth & { name: string; root: string; first?: boolean; widths?: number[] }) {
  const [w, h] = (depth.ratio ?? "1920 / 1080").split(" / ").map(Number);
  return (
    <Depth {...depth}>
      <img src={`${root}decor/${name}-${widths[1]}.webp`} srcSet={widths.map((x) => `${root}decor/${name}-${x}.webp ${x}w`).join(", ")} sizes="max(106vw, 188vh)"
        width={w} height={h} alt="" decoding="async" {...(first ? { fetchPriority: "high" } : { loading: "lazy" })} />
      {children}
    </Depth>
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

/** The panorama: moon, the apple, and the city in front of it. */
function Hero({ c, root }: { c: Copy; root: string }) {
  const h = c.hero;
  return (
    <header className="hero" id="top">
      <div className="hero-in">
        <div className="scene" aria-hidden="true" data-live>
          <Layer name="city-sky" root={root} z={0} d={-3} first />
          <Depth z={0.02} d={-6}><div className="moon"><i /></div></Depth>
          <Layer name="city-far" root={root} z={0.07} d={5} first />
          <Layer name="city-near" root={root} z={0.2} d={15} first />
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

/** On the roofs: My mods on a billboard. One window is lit, the page goes in through it. */
function Roof({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="roof" aria-labelledby="h-mods" top={<Joint is="city-edge" root={root} h={900} />} scene={
      <div className="cam">
        <Layer name="roofs" root={root} z={0} d={-10} ratio="1496 / 696" widths={[748, 1496]}>
          <i className="pane" />
          <img className="win" src={`${root}decor/window-1200.webp`} width={1200} height={1500} alt="" loading="lazy" decoding="async" />
        </Layer>
      </div>
    }>
      <div className="over wrap">
        <Label at="features" id="h-mods" title={c.mods.title} a={-1.6}><p>{c.mods.text}</p></Label>
        <div className="board billboard"><Cap id="mods" root={root} lang={c.lang} /></div>
      </div>
    </Place>
  );
}

/** Behind the lit window: the top floor, and six real checkboxes, each lights its portrait. CSS only, so they work without JS. */
function TopFloor({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="top-floor" turn="window" aria-labelledby="h-flip" top={<Joint is="ledge" root={root} h={170} still />} scene={
      <div className="cam">
        <Layer name="window-back" root={root} z={0.06} d={-9} />
        <Layer name="window-front" root={root} z={0.16} d={16} />
      </div>
    }>
      <div className="over wrap">
        <Label at="switches" id="h-flip" title={c.flip.title} a={1.4}><p>{c.flip.text}</p></Label>
        <fieldset className="floor">
          <legend className="sr-only">{c.flip.legend}</legend>
          {ROOMS.map((r, i) => {
            const pic = <img src={`${root}decor/hero-${i}-480.webp`} width={480} height={960} alt="" loading="lazy" decoding="async" />;
            return (
              <div className="flat" key={i} style={{ "--i": i, "--c": r.color, "--a": `${[-2, 1.2, -1.4, 1.8, -2.3, 1.4][i]}deg` } as CSSProperties}>
                <input type="checkbox" role="switch" id={`room-${i}`} defaultChecked={r.on} />
                <label htmlFor={`room-${i}`}>
                  <span className="room" aria-hidden="true"><span className="dark">{pic}</span><span className="lit">{pic}</span></span>
                  <span className="name"><b>{r.name[c.lang]}</b><small>{r.kind[c.lang]}</small><i className="sw" aria-hidden="true" /></span>
                </label>
              </div>
            );
          })}
          <p className="count" aria-hidden="true">{c.flip.count}</p>
        </fieldset>
      </div>
    </Place>
  );
}

/** Street level: past the balcony and under the arch, the Store is a shop. */
function Street({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="street" aria-labelledby="h-store" top={<Joint is="arch" root={root} h={1560} />} scene={
      <div className="cam">
        <Layer name="alley-back" root={root} z={0.08} d={-6} />
        <Layer name="alley-front" root={root} z={0.17} d={12} />
      </div>
    }>
      <div className="over wrap">
        <Label at="store" id="h-store" title={c.store.title} a={1.2}><p>{c.store.text}</p><p>{c.store.sensitive}</p></Label>
        <div className="board shop"><Cap id="store" root={root} lang={c.lang} /></div>
      </div>
    </Place>
  );
}

/** Under the street: the ground, the broken vault, the hall, then posters and notices. */
function Station({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="station" top={<Joint is="earth" root={root} h={1800} />} scene={
      <div className="cam">
        <Layer name="hall-back" root={root} z={0.1} d={-8} />
        <Layer name="hall-front" root={root} z={0.3} d={18} />
      </div>
    }>
      <div className="over wrap wall" id="station">
        <section className="poster" aria-labelledby="h-home">
          <h2 className="tag" id="h-home" style={lean(-1.4)}>{c.home.title}</h2>
          <p>{c.home.text}</p>
          <Cap id="home" root={root} lang={c.lang} />
        </section>
        <section className="poster" aria-labelledby="h-fps">
          <h2 className="tag" id="h-fps" style={lean(1)}>{c.fps.title}</h2>
          <p>{c.fps.text}</p>
          <Cap id="fps" root={root} lang={c.lang} />
        </section>
        <ul className="notes">
          {c.notes.map((n, i) => <li key={n.name} style={lean([-1.4, 1, -0.8][i])}><h3>{n.name}</h3><p>{n.text}</p></li>)}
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
    <Place is="machines" turn="fire" top={<Joint is="ledge" root={root} h={170} still />} scene={<>
      <div className="gate"><div className="cam">
        <Layer name="foundry-back" root={root} z={0.07} d={-8} />
        <Layer name="foundry-front" root={root} z={0.2} d={12} />
      </div></div>
      <img className="fire" src={`${root}decor/fire-1600.webp`} srcSet={`${root}decor/fire-800.webp 800w, ${root}decor/fire-1600.webp 1600w`} sizes="max(100vw, 62rem)" width={1600} height={640} alt="" loading="lazy" decoding="async" />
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
    <Place is="door" turn="door" aria-labelledby="h-door" top={<Joint is="ledge" root={root} h={170} still />} scene={
      <div className="cam">
        <Depth z={0} d={0}>
          <div className="room-in">
            <img data-in="0" src={`${root}decor/room-back-660.webp`} width={660} height={1054} alt="" loading="lazy" decoding="async" />
            <img data-in="1" src={`${root}decor/room-front-660.webp`} width={660} height={1054} alt="" loading="lazy" decoding="async" />
          </div>
          <img src={`${root}decor/door-1920.webp`} srcSet={`${root}decor/door-960.webp 960w, ${root}decor/door-1920.webp 1920w`} sizes="max(106vw, 188vh)" width={1920} height={1080} alt="" loading="lazy" decoding="async" />
          <i className="spill" />
          <div className="entry"><span className="leaf l"><i /><b /></span><span className="leaf r"><i /><b /></span></div>
        </Depth>
      </div>
    }>
      <div className="over wrap words" id="door">
        <h2 id="h-door">{c.door.title}</h2>
        <div className="words-in">
          <p className="lede">{c.door.text}</p>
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
