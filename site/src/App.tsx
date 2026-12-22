import type { CSSProperties, ReactNode } from "react";
import { FILES, KINDS, RELEASES, REPO, dl, type Copy } from "./content";
import { shots, type Lang, type ShotId } from "./shots";

// Rendered to static HTML at build time; the little that runs in the browser is src/main.ts.

/** Each control leans by its own small angle, like in the app. */
const lean = (deg: number) => ({ "--a": `${deg}deg` }) as CSSProperties;

function Btn({ href, tone = "main", a, children, ...rest }: { href: string; tone?: "main" | "quiet"; a: number; children: ReactNode; "data-for"?: string }) {
  return <a className={`btn btn-${tone}`} href={href} style={lean(a)} {...rest}><span>{children}</span></a>;
}

/** A capture, or its tighter crop on a phone. */
function Cap({ id, root, lang, eager }: { id: ShotId; root: string; lang: Lang; eager?: boolean }) {
  const { size, phone, alt } = shots[id];
  return (
    <picture className={`cap cap-${id}`}>
      <source media="(max-width: 639px)" srcSet={`${root}shots/${id}-m-${lang}.webp`} width={phone[0]} height={phone[1]} />
      <img src={`${root}shots/${id}-${lang}.webp`} width={size[0]} height={size[1]} alt={alt[lang]} loading={eager ? undefined : "lazy"} decoding="async" />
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

function Hero({ c, root }: { c: Copy; root: string }) {
  const h = c.hero;
  return (
    <header className="hero" id="top">
      <div className="scene" data-scene={root}>
        <picture>
          <source media="(max-width: 899px)" srcSet={`${root}scene/tall-still.webp`} width={300} height={460} />
          <img src={`${root}scene/wide-still.webp`} width={640} height={360} alt="" fetchPriority="high" />
        </picture>
      </div>
      <div className="wrap hero-in">
        <h1>{h.title}</h1>
        <p className="lede">{h.lede}</p>
        <p className="phone-only note">{h.phone}</p>
        <div className="row dl">
          <Btn href={dl(FILES.windows.installer)} a={-1.6} data-for="windows">{c.dlWindows}</Btn>
          <Btn href={dl(FILES.linux.installer)} a={1.3} data-for="linux">{c.dlLinux}</Btn>
        </div>
        <p className="small"><span className="mac-only">{h.noMac} </span><a href={RELEASES}>{h.releases}</a></p>
        <p className="small">{h.early} <a href={`${REPO}/issues`}>{h.issues}</a></p>
        <p className="small">{h.fan}</p>
      </div>
    </header>
  );
}

const ico = (root: string, id: string) => ({ maskImage: `url(${root}brand/kinds/${id}.svg)` }) as CSSProperties;

/** Not a capture: real Store captures show other people's pictures. */
function StoreDrawing({ c, root }: { c: Copy; root: string }) {
  const cards = [0, 1, 2, 0].map((k) => KINDS[k]);
  return (
    <div className="shop" role="img" aria-label={c.store.drawing}>
      <div className="shop-tabs">
        {KINDS.map((k) => <i key={k.id} style={{ "--k": k.color } as CSSProperties}><b style={ico(root, k.id)} /></i>)}
      </div>
      <div className="shop-panel">
        {cards.map((k, i) => (
          <div key={i} className={`shop-card${i === 3 ? " veiled" : ""}`} style={{ "--k": k.color } as CSSProperties}>
            <div className="shop-pic"><b style={ico(root, k.id)} />{i === 3 && <em>{c.store.show}</em>}</div>
            <span>{c.store.sample[i] ?? "\u00a0"}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

function Features({ c, root }: { c: Copy; root: string }) {
  return (
    <div id="features">
      <section className="wrap sec sec-mods" aria-labelledby="h-mods">
        <div className="head">
          <h2 id="h-mods">{c.mods.title}</h2>
          <div className="text"><p>{c.mods.text}</p><p>{c.mods.update}</p></div>
        </div>
        <Cap id="mods" root={root} lang={c.lang} />
      </section>
      <section className="wrap sec split" aria-labelledby="h-home">
        <div className="text">
          <h2 id="h-home">{c.home.title}</h2>
          <p>{c.home.text}</p>
          <ul className="urgency">{c.home.list.map((l) => <li key={l}>{l}</li>)}</ul>
        </div>
        <Cap id="home" root={root} lang={c.lang} />
      </section>
      <section className="wrap sec split flip" aria-labelledby="h-store">
        <div className="text">
          <h2 id="h-store">{c.store.title}</h2>
          <p>{c.store.text}</p>
          <p>{c.store.sensitive}</p>
        </div>
        <StoreDrawing c={c} root={root} />
      </section>
      <section className="wrap sec split" aria-labelledby="h-fps">
        <div className="text">
          <h2 id="h-fps">{c.fps.title}</h2>
          <p>{c.fps.text}</p>
          <p>{c.fps.when}</p>
        </div>
        <Cap id="fps" root={root} lang={c.lang} />
      </section>
      <section className="wrap sec">
        <div className="more">
          {c.more.map((m) => <div key={m.name}><h3>{m.name}</h3><p>{m.text}</p></div>)}
        </div>
        <p className="small captures">{c.captures}</p>
      </section>
    </div>
  );
}

function Install({ c }: { c: Copy }) {
  const { win, linux } = c.install;
  return (
    <section className="wrap sec" id="install" aria-labelledby="h-install">
      <div className="head">
        <h2 id="h-install">{c.install.title}</h2>
        <p className="note">{c.install.early}</p>
      </div>
      <div className="os">
        <div data-os-panel="windows">
          <h3>Windows</h3>
          {win.lines.map((l) => <p key={l}>{l}</p>)}
          <div className="row">
            <Btn href={dl(FILES.windows.installer)} a={-1.2}>{win.get}</Btn>
            <a href={dl(FILES.windows.raw)}>{win.raw}</a>
          </div>
        </div>
        <div data-os-panel="linux">
          <h3>Linux</h3>
          {linux.lines.map((l) => <p key={l}>{l}</p>)}
          <pre tabIndex={0}><code id="linux-code">{linux.code}</code></pre>
          <div className="row">
            <Btn href={dl(FILES.linux.installer)} a={1.4}>{linux.get}</Btn>
            <button type="button" className="btn btn-quiet js-only" style={lean(-1.8)} data-copy="linux-code" data-done={linux.copied}><span>{linux.copy}</span></button>
            <span className="sr-only" role="status" />
            <a href={dl(FILES.linux.raw)}>{linux.raw}</a>
          </div>
        </div>
      </div>
      <p className="small">{c.install.link}</p>
    </section>
  );
}

function Touches({ c }: { c: Copy }) {
  const t = c.touches;
  return (
    <section className="wrap sec split top" id="privacy" aria-labelledby="h-touch">
      <div className="text">
        <h2 id="h-touch">{t.title}</h2>
        <p>{t.lede}</p>
      </div>
      <dl className="lines">
        {[...t.items, { name: t.undoName, text: t.undo }].map((x) => <div key={x.name}><dt>{x.name}</dt><dd>{x.text}</dd></div>)}
      </dl>
    </section>
  );
}

function Faq({ c }: { c: Copy }) {
  return (
    <section className="wrap sec split top" id="faq" aria-labelledby="h-faq">
      <h2 id="h-faq">{c.faq.title}</h2>
      <div className="lines faq">
        {c.faq.items.map((f) => <details key={f.q}><summary>{f.q}</summary><p>{f.a}</p></details>)}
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
        <Features c={c} root={root} />
        <Install c={c} />
        <Touches c={c} />
        <Faq c={c} />
      </main>
      <Footer c={c} root={root} />
    </>
  );
}
