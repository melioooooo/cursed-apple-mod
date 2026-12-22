import type { CSSProperties, ReactNode } from "react";
import { FILES, RELEASES, REPO, ROOMS, dl, type Copy } from "./content";
import { Archway, Beams, Cornice, Earth, Rooftops } from "./drawn";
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

type Spot = [x: number, y: number, r: number];
interface Depth { z: number; d: number; spots?: Spot[]; children?: ReactNode; ratio?: string }

/** One depth of a scene. `z`: how much closer it comes while scrolling, `d`: how many pixels it follows the pointer
    (src/life.ts). `spots` are its lamps, in % of the picture: they flicker and answer. */
function Depth({ z, d, spots = [], children, ratio = "1920 / 1080" }: Depth) {
  return (
    <div className="layer" data-z={z} data-d={d} style={{ "--ratio": ratio } as CSSProperties}>
      {children}
      {spots.map(([x, y, r]) => <i key={`${x} ${y}`} className="spot" data-spot="" style={{ "--x": `${x}%`, "--y": `${y}%`, "--r": `${r * 2}%` } as CSSProperties} />)}
    </div>
  );
}

function Layer({ name, root, first, widths = [960, 1920], ...depth }: Depth & { name: string; root: string; first?: boolean; widths?: number[] }) {
  const [w, h] = (depth.ratio ?? "1920 / 1080").split(" / ").map(Number);
  return (
    <Depth {...depth}>
      <img src={`${root}decor/${name}-${widths[1]}.webp`} srcSet={widths.map((x) => `${root}decor/${name}-${x}.webp ${x}w`).join(", ")} sizes="max(106vw, 188vh)"
        width={w} height={h} alt="" decoding="async" {...(first ? { fetchPriority: "high" } : { loading: "lazy" })} />
    </Depth>
  );
}

/** A storey: its scene fills the window and stays while the storey's papers slide over it. `top` is the drawn joint
    with the storey above, it goes up with the page and uncovers the scene. */
function Place({ is, scene, top, children, ...rest }: { is: string; scene: ReactNode; top?: ReactNode; children: ReactNode; id?: string; "aria-labelledby"?: string }) {
  const Tag = rest["aria-labelledby"] ? "section" : "div";
  return (
    <Tag className={`place ${is}`} {...rest}>
      <div className="scene" aria-hidden="true" data-live>{scene}</div>
      {top}
      <div className="over wrap">{children}</div>
    </Tag>
  );
}

/** A title on its paper tag, its words on a dark plate: readable whatever is behind. */
function Label({ id, title, a, children }: { id: string; title: string; a: number; children: ReactNode }) {
  return <div className="label"><h2 className="tag" id={id} style={lean(a)}>{title}</h2><div className="plate">{children}</div></div>;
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
          <Layer name="city-near" root={root} z={0.2} d={15} first spots={[[94.6, 49.5, 5], [87.5, 80, 6], [42.6, 83, 4.5], [50.5, 83, 4.5]]} />
        </div>
        <div className="wrap">
          <h1>{h.title}</h1>
          <p className="lede">{h.lede}</p>
          <Downloads c={c} />
          <div className="hero-motion"><Motion /><span>{c.nav.motionOff}</span></div>
        </div>
        <Rooftops />
      </div>
      <div className="wrap hero-foot">
        <p className="phone-only note">{h.phone}</p>
        <p className="small">{h.early}<span className="mac-only"> {h.noMac}</span></p>
        <p className="small"><a href={RELEASES}>{h.releases}</a><a href={`${REPO}/issues`}>{c.footer.issues}</a></p>
      </div>
    </header>
  );
}

/** On the roofs: My mods on a billboard. */
function Roof({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="roof" id="features" aria-labelledby="h-mods" scene={
      <Layer name="roofs" root={root} z={0.14} d={-12} ratio="1496 / 696" widths={[748, 1496]} spots={[[47, 32, 9], [48, 62, 10], [83, 45, 9], [9, 55, 9], [92, 72, 8]]} />
    }>
      <Label id="h-mods" title={c.mods.title} a={-1.6}><p>{c.mods.text}</p></Label>
      <div className="board billboard"><Cap id="mods" root={root} lang={c.lang} /></div>
    </Place>
  );
}

/** The facade: the big window of the top floor, then six real checkboxes, each lights its window. CSS only, so they work without JS. */
function Facade({ c, root }: { c: Copy; root: string }) {
  return (
    <section className="facade" aria-labelledby="h-flip">
      <Cornice />
      <div className="top-floor">
        <div className="wrap head"><h2 id="h-flip">{c.flip.title}</h2><p>{c.flip.text}</p></div>
        {/* The figure is cut out of the picture and steps out of its leaning frame. */}
        <div className="scene stage" aria-hidden="true" data-live>
          <div className="frame">
            <Layer name="window-back" root={root} z={0.05} d={-9} spots={[[66.4, 53.5, 4], [82, 43, 4], [79.5, 51, 4], [89.5, 57.5, 9], [44.1, 64, 4], [51.9, 67.5, 5], [36.3, 29, 7], [28.4, 32, 6]]} />
          </div>
          <Layer name="window-front" root={root} z={0.1} d={16} />
        </div>
      </div>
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
    </section>
  );
}

/** Street level: through the archway and the railings, the Store is a shop. */
function Street({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="street" aria-labelledby="h-store" top={<Archway />} scene={<>
      <Layer name="alley-back" root={root} z={0.08} d={-6} spots={[[65.4, 22.5, 9], [58.3, 29, 4.5], [52.1, 37, 4.5], [56.2, 48.5, 5], [68, 52.5, 5]]} />
      <Layer name="alley-front" root={root} z={0.42} d={20} />
    </>}>
      <Label id="h-store" title={c.store.title} a={1.2}><p>{c.store.text}</p><p>{c.store.sensitive}</p></Label>
      <div className="board shop"><Cap id="store" root={root} lang={c.lang} /></div>
    </Place>
  );
}

/** Three cars; the riders (not lazy: they come from off screen) are the heroes who do not live on the facade. The scroll drives it (src/life.ts). */
function Train({ root }: { root: string }) {
  return (
    <div className="train" data-train="">
      {[[0, 1], [2, 3], [4, 5]].map((riders, i) => (
        <div className="car" key={i}>
          <span className="door-pair" />
          {[riders[0], null, riders[1]].map((r, j) => <span className="pane" key={j}>{r !== null && <img src={`${root}decor/rider-${r}-300.webp`} width={300} height={320} alt="" fetchPriority="low" decoding="async" />}</span>)}
          <span className="door-pair" />
        </div>
      ))}
    </div>
  );
}

/** Under the street: earth, vaults, the train through the hall, then posters and notices. */
function Station({ c, root }: { c: Copy; root: string }) {
  return (
    <Place is="station" top={<Earth />} scene={<>
      <Layer name="hall-back" root={root} z={0.1} d={-8} spots={[[9.4, 45, 7], [91, 45, 7], [50, 60, 6], [27.5, 58, 6], [73, 58, 6]]} />
      <Train root={root} />
      <Layer name="hall-front" root={root} z={0.3} d={18} />
    </>}>
      <div className="wall">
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

/** The basement: how to install, and the facts people check first. */
function Install({ c, root }: { c: Copy; root: string }) {
  const { win, linux, facts } = c.install;
  return (
    <Place is="machines" top={<Beams />} scene={<>
      <Layer name="foundry-back" root={root} z={0.07} d={-8} spots={[[7, 64, 8], [93, 63, 8], [50, 77, 9], [20.8, 65, 6], [79.8, 65, 6], [36, 64, 5], [64.5, 64, 5]]} />
      <Layer name="foundry-front" root={root} z={0.2} d={12} spots={[[49.8, 25.4, 2.2], [49.6, 48.5, 6]]} />
    </>}>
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
    </Place>
  );
}

/** The last stop: the apple's door. The scroll opens it (--open, src/life.ts); reaching for a download opens it wide. */
function Door({ c, root }: { c: Copy; root: string }) {
  return (
    <section className="door" aria-labelledby="h-door">
      <Cornice />
      <div className="wrap">
        <div className="words">
          <h2 id="h-door">{c.door.title}</h2>
          <p className="lede">{c.door.text}</p>
          <Downloads c={c} />
          <p className="phone-only">{c.door.phone}</p>
        </div>
        <div className="entry" aria-hidden="true" data-live data-door="">
          <div className="room-in"><img src={`${root}decor/room-600.webp`} width={600} height={900} alt="" loading="lazy" decoding="async" /></div>
          <span className="leaf l" /><span className="leaf r" />
        </div>
      </div>
    </section>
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
        <Facade c={c} root={root} />
        <Street c={c} root={root} />
        <Station c={c} root={root} />
        <Install c={c} root={root} />
        <Door c={c} root={root} />
      </main>
      <div className="lift js-only" aria-hidden="true" data-lift=""><i /></div>
      <Footer c={c} root={root} />
    </>
  );
}
