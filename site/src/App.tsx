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

function Hero({ c, root }: { c: Copy; root: string }) {
  const h = c.hero;
  return (
    <header className="hero" id="top">
      <div className="hero-in">
        <div className="scene" data-scene={root}>
          <picture>
            <source media="(max-width: 899px)" srcSet={`${root}scene/tall-still.webp`} width={300} height={460} />
            <img src={`${root}scene/wide-still.webp`} width={640} height={360} alt="" fetchPriority="high" />
          </picture>
        </div>
        <div className="wrap">
          <h1>{h.title}</h1>
          <p className="lede">{h.lede}</p>
          <Downloads c={c} />
        </div>
      </div>
      <div className="wrap hero-foot">
        <p className="phone-only note">{h.phone}</p>
        <p className="small">{h.early}<span className="mac-only"> {h.noMac}</span></p>
        <p className="small"><a href={RELEASES}>{h.releases}</a><a href={`${REPO}/issues`}>{c.footer.issues}</a></p>
      </div>
    </header>
  );
}

/** On the roof: My mods on a lit billboard. */
function Roof({ c, root }: { c: Copy; root: string }) {
  return (
    <section className="place roof" id="features" aria-labelledby="h-mods">
      <div className="wrap">
        <div className="head"><h2 id="h-mods">{c.mods.title}</h2><p>{c.mods.text}</p></div>
        <div className="board"><Cap id="mods" root={root} lang={c.lang} /></div>
      </div>
    </section>
  );
}

/** The facade: six real checkboxes, each lights its window. CSS only, so it works without JS. */
function Facade({ c }: { c: Copy }) {
  return (
    <section className="place facade" aria-labelledby="h-flip">
      <div className="wrap">
        <div className="head"><h2 id="h-flip">{c.flip.title}</h2><p>{c.flip.text}</p></div>
        <fieldset className="floor">
          <legend className="sr-only">{c.flip.legend}</legend>
          {ROOMS.map((r, i) => (
            <div className="flat" key={i} style={{ "--i": i, "--c": r.color, "--a": `${[-2.2, 1.6, -1.2, 2.1, -1.7, 1.3][i]}deg` } as CSSProperties}>
              <input type="checkbox" role="switch" id={`room-${i}`} defaultChecked={r.on} />
              <label htmlFor={`room-${i}`}>
                <span className="room" aria-hidden="true" />
                <span className="plate"><b>{r.name[c.lang]}</b><small>{r.kind[c.lang]}</small><i className="sw" aria-hidden="true" /></span>
              </label>
            </div>
          ))}
          <p className="count" aria-hidden="true">{c.flip.count}</p>
        </fieldset>
      </div>
    </section>
  );
}

/** Street level: the Store is a shop. */
function Street({ c, root }: { c: Copy; root: string }) {
  return (
    <section className="place street" aria-labelledby="h-store">
      <div className="wrap shop">
        <div className="sign"><h2 id="h-store">{c.store.title}</h2></div>
        <div className="awning" aria-hidden="true" />
        <div className="pane"><Cap id="store" root={root} lang={c.lang} /></div>
        <div className="riser"><p>{c.store.text}</p><p>{c.store.sensitive}</p></div>
      </div>
    </section>
  );
}

/** Under the street: posters and notices on a station wall. */
function Station({ c, root }: { c: Copy; root: string }) {
  return (
    <div className="place station">
      <div className="earth" aria-hidden="true" />
      <div className="wrap wall">
        <section className="poster p-home" aria-labelledby="h-home">
          <h2 id="h-home">{c.home.title}</h2>
          <p>{c.home.text}</p>
          <Cap id="home" root={root} lang={c.lang} />
        </section>
        <section className="poster p-fps" aria-labelledby="h-fps">
          <h2 id="h-fps">{c.fps.title}</h2>
          <p>{c.fps.text}</p>
          <Cap id="fps" root={root} lang={c.lang} />
        </section>
        <ul className="notes">
          {c.notes.map((n, i) => <li key={n.name} style={lean([-1.1, 0.8, -0.6][i])}><h3>{n.name}</h3><p>{n.text}</p></li>)}
        </ul>
        <p className="small captures">{c.captures}</p>
      </div>
      <div className="tunnel" aria-hidden="true" data-live><div className="train" /></div>
    </div>
  );
}

/** The machine room: how to install, and the facts people check first. */
function Install({ c }: { c: Copy }) {
  const { win, linux, facts } = c.install;
  return (
    <div className="place machines">
      <section className="wrap" id="install" aria-labelledby="h-install">
        <h2 id="h-install">{c.install.title}</h2>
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
            {facts.map((x, i) => <div key={x.name} style={{ "--i": i } as CSSProperties}><dt>{x.name}</dt><dd>{x.text}</dd></div>)}
          </dl>
        </details>
      </section>
      <section className="wrap faq" id="faq" aria-labelledby="h-faq">
        <h2 id="h-faq">{c.faq.title}</h2>
        <div className="lines">
          {c.faq.items.map((f) => <details key={f.q}><summary>{f.q}</summary><p>{f.a}</p></details>)}
        </div>
      </section>
    </div>
  );
}

/** Windows of scripts/places.py door() that go on and off: x from the middle, y from the bottom, in art pixels. */
const WINDOWS = [[-192, 172], [-82, 124], [72, 148], [182, 196]];

/** The last stop: the door at the foot of the apple. */
function Door({ c }: { c: Copy }) {
  return (
    <section className="place door" aria-labelledby="h-door">
      <div className="lights" aria-hidden="true" data-live>
        {WINDOWS.map(([x, y], i) => <i key={x} style={{ "--x": x, "--y": y, "--i": i } as CSSProperties} />)}
        <b />
      </div>
      <div className="wrap">
        <h2 id="h-door">{c.door.title}</h2>
        <p className="lede">{c.door.text}</p>
        <Downloads c={c} />
        <p className="phone-only">{c.door.phone}</p>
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
        <p className="small">{f.unofficial} {f.made}</p>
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
        <Facade c={c} />
        <Street c={c} root={root} />
        <Station c={c} root={root} />
        <Install c={c} />
        <Door c={c} />
      </main>
      <Footer c={c} root={root} />
    </>
  );
}
