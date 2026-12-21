import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type ReactNode } from "react";
import { FILES, KINDS, RELEASES, REPO, dl, type Copy, type Step } from "./content";
import { focus, shots, walkthroughRecording, type Box, type Lang, type Pic, type Shot, type ShotId } from "./shots";

// Which design proposal this build is (a, b or c), set by SITE_VARIANT in vite.config.ts.
declare const __V__: "a" | "b" | "c";

// Same seven angles as Theme.poses in the app (ui/theme.slint).
const POSES = [-2, -1.4, -2.6, -1, -1.8, 1.2, -2.3];
const pose = (n: number): CSSProperties => ({ ["--a" as string]: `${POSES[Math.abs(n) % 7]}deg` });
const tilt = (deg: number): CSSProperties => ({ ["--a" as string]: `${deg}deg` });

type Platform = "windows" | "linux" | "mac" | "phone" | "other";

function detectPlatform(): Platform {
  const nav = navigator as Navigator & { userAgentData?: { mobile?: boolean; platform?: string } };
  const ua = navigator.userAgent;
  if (nav.userAgentData?.mobile || /Android|iPhone|iPad|iPod|Mobile/i.test(ua)) return "phone";
  const plat = `${nav.userAgentData?.platform ?? ""} ${navigator.platform} ${ua}`;
  if (/Win/i.test(plat)) return "windows";
  if (/Mac/i.test(plat)) return "mac";
  if (/Linux|X11|CrOS/i.test(plat)) return "linux";
  return "other";
}

function Btn({ href, tone = "blue", n, children, ...rest }: { href: string; tone?: "blue" | "smoke"; n: number; children: ReactNode } & Record<string, unknown>) {
  return (
    <a className={`btn btn-${tone}`} href={href} style={pose(n)} {...rest}>
      <span>{children}</span>
    </a>
  );
}

function Title({ as: Tag = "h2", n = 0, size, children, id }: { as?: "h1" | "h2" | "h3"; n?: number; size?: "s"; children: ReactNode; id?: string }) {
  return (
    <Tag className={`title-tag${size ? " title-s" : ""}`} id={id} style={tilt(n % 2 ? 1.2 : -2.5)}>
      <span>{children}</span>
    </Tag>
  );
}

function Lines({ x = 500, y = 60 }: { x?: number; y?: number }) {
  // Thin lines radiating from one point, like the app's background. Static.
  const lines = Array.from({ length: 40 }, (_, i) => {
    const a = ((i * 137.508) % 360) * (Math.PI / 180);
    return <line key={i} x1="0" y1="0" x2={Math.cos(a) * 3000} y2={Math.sin(a) * 3000} />;
  });
  return (
    <svg className="lines" aria-hidden="true" focusable="false" viewBox="-1000 -600 2000 1200" preserveAspectRatio="xMidYMid slice">
      <g transform={`translate(${x} ${y})`}>{lines}</g>
    </svg>
  );
}

const ico = (root: string, id: string): CSSProperties => ({ WebkitMaskImage: `url(${root}brand/kinds/${id}.svg)`, maskImage: `url(${root}brand/kinds/${id}.svg)` });
const ar = (p: Pic) => `${p.width} / ${p.height}`;

/** A capture, or its tighter phone crop under 640 px. Never scaled up past 1:1 by design. */
function Cap({ id, root, lang, eager, sizes, box }: { id: ShotId; root: string; lang: Lang; eager?: boolean; sizes?: string; box?: boolean }) {
  const s: Shot = shots[id];
  const f = focus[id];
  const url = (p: Pic) => `${root}shots/${p.file}.webp`;
  const pct = (b: Box, p: Pic) => ({ left: `${(b.x / p.width) * 100}%`, top: `${(b.y / p.height) * 100}%`, width: `${(b.w / p.width) * 100}%`, height: `${(b.h / p.height) * 100}%` });
  return (
    <span className="cap" style={{ ["--ar-d" as string]: ar(s.desktop), ["--ar-m" as string]: ar(s.mobile ?? s.desktop), ["--w-d" as string]: `${s.desktop.width}px` }}>
      <picture>
        {s.mobile && <source media="(max-width: 639px)" srcSet={url(s.mobile)} width={s.mobile.width} height={s.mobile.height} />}
        <img src={url(s.desktop)} width={s.desktop.width} height={s.desktop.height} alt={s.alt[lang]} loading={eager ? "eager" : "lazy"} decoding="async" />
      </picture>
      {box && f?.desktop && <span className="focus only-d" style={pct(f.desktop, s.desktop)} />}
      {box && (f?.mobile ?? f?.desktop) && <span className="focus only-m" style={pct((f?.mobile ?? f?.desktop)!, s.mobile ?? s.desktop)} />}
    </span>
  );
}

function Photo({ id, root, c, caption, a = -0.8, eager, sizes, className = "", sample }: { id: ShotId; root: string; c: Copy; caption?: string; a?: number; eager?: boolean; sizes?: string; className?: string; sample?: boolean }) {
  return (
    <figure className={`photo ${className}`} style={tilt(a)}>
      <Cap id={id} root={root} lang={c.lang} eager={eager} sizes={sizes} />
      {(caption || (sample && shots[id].sample)) && (
        <figcaption>
          {caption}
          {sample && shots[id].sample && <span className="sample">{caption ? " " : ""}{c.sample}</span>}
        </figcaption>
      )}
    </figure>
  );
}

function Hero({ c, root, platform }: { c: Copy; root: string; platform: Platform | null }) {
  const win = <Btn key="w" href={dl(FILES.windows.installer)} tone={platform === "linux" ? "smoke" : "blue"} n={0}>{c.dlWindows}</Btn>;
  const lin = <Btn key="l" href={dl(FILES.linux.installer)} tone={platform === "windows" ? "smoke" : "blue"} n={4}>{c.dlLinux}</Btn>;
  const order = platform === "linux" ? [lin, win] : [win, lin];
  return (
    <header className="hero" id="top">
      {__V__ === "b" && <Lines x={620} y={-80} />}
      <div className="wrap hero-grid">
        {__V__ !== "b" && <span className="hero-mark" aria-hidden="true" />}
        <h1 className="h1">
          {c.hero.title.map((l, k) => (
            <span key={l} className={`h1-line h1-line-${k}`}>{l}{k < c.hero.title.length - 1 ? " " : ""}</span>
          ))}
        </h1>
        <div className="hero-copy">
          <p className="lede">{c.hero.lede}</p>
          <div className="hero-act">
          {platform === "phone" ? (
            <p className="note" role="note">{c.hero.phone}</p>
          ) : (
            <div className="dl-row">{order}</div>
          )}
          <p className="small">
            {platform === "windows" || platform === "linux" ? `${c.hero.suggested} ` : ""}
            {platform === "mac" ? `${c.hero.noMac} ` : ""}
            <a href={RELEASES}>{c.hero.releases}</a>
          </p>
          <p className="small">{c.hero.early} <a href={`${REPO}/issues`}>{c.hero.issues}</a></p>
          </div>
        </div>
        <div className="hero-shot">
          <Photo id="app" root={root} c={c} caption={c.hero.caption} a={-0.6} eager sample />
        </div>
      </div>
    </header>
  );
}

function FeatName({ children, a }: { children: ReactNode; a: number }) {
  return <h3 className="feat-name" style={tilt(a)}><span>{children}</span></h3>;
}

function Features({ c, root }: { c: Copy; root: string }) {
  const f = c.features;
  const kind = (k: (typeof KINDS)[number], n: number) => (
    <li key={k.id} className="kind-chip" style={{ ...pose(n), ["--k" as string]: k.color }}>
      <span className="kind-sq" aria-hidden="true"><i style={ico(root, k.id)} /></span>
      <span>{k.name[c.lang]}</span>
    </li>
  );
  return (
    <section className="section features" id="features" aria-labelledby="h-features">
      <div className="wrap">
        <div className="sec-head">
          <Title id="h-features">{f.title}</Title>
          <p className="sec-lede">{f.intro}</p>
        </div>

        {/* Home: the loadout strip runs wide under its text */}
        <article className="feat feat-home">
          <div className="feat-text">
            <FeatName a={-1.8}>{f.home.name}</FeatName>
            <p>{f.home.text}</p>
            <p className="aside">{f.home.extra}</p>
          </div>
          <Photo id="loadout" root={root} c={c} caption={f.captions.loadout} a={0.7} />
        </article>

        {/* My mods: two crops pinned side by side, text and colours beside them */}
        <article className="feat feat-mods">
          <div className="pair">
            <Photo id="list" root={root} c={c} a={-1} className="pair-a" />
            <Photo id="heroes" root={root} c={c} a={1.4} className="pair-b" />
          </div>
          <div className="feat-text">
            <FeatName a={1.2}>{f.mods.name}</FeatName>
            <p>{f.mods.text}</p>
            <p className="aside">{f.captions.list}</p>
            <p className="kinds-line">{f.mods.kinds}</p>
            <ul className="kind-row">{KINDS.map((k, i) => kind(k, i + 1))}</ul>
          </div>
        </article>
      </div>

      {/* Store: a paper band, like the Store page in the app */}
      <div className="band-paper">
        <div className="wrap feat feat-store">
          <div className="feat-text">
            <FeatName a={-1.4}>{f.store.name}</FeatName>
            <p>{f.store.text}</p>
            <p>{f.store.oneClick}</p>
          </div>
          <ul className="tiles" aria-label={f.store.kindsNote}>
            {KINDS.map((k, i) => (
              <li key={k.id} className="tile" style={{ ...pose(i + 2), ["--k" as string]: k.color }}>
                <span className="tile-sq" aria-hidden="true"><i style={ico(root, k.id)} /></span>
                <span className="tile-name">{k.name[c.lang]}</span>
              </li>
            ))}
          </ul>
        </div>
      </div>

      <div className="wrap">
        {/* FPS: the six steps drawn as a ruler, the two captures beside */}
        <article className="feat feat-fps">
          <div className="feat-text">
            <FeatName a={1}>{f.fps.name}</FeatName>
            <p>{f.fps.text}</p>
            <div className="ruler">
              <ol className="levels">
                {f.fps.levels.map((l, i) => (<li key={l} className="chip" style={pose(i + 3)}><span>{l}</span></li>))}
              </ol>
              <p className="ruler-ends" aria-hidden="true"><span>{f.fps.ends[0]}</span><span>{f.fps.ends[1]}</span></p>
            </div>
          </div>
          <div className="stack">
            <Photo id="fpsSlider" root={root} c={c} a={0.9} className="stack-a" />
            <Photo id="fpsModal" root={root} c={c} a={-1.2} className="stack-b" caption={f.captions.fps} />
          </div>
        </article>

        {/* Share, then profiles and trash as two small notes */}
        <article className="feat feat-share">
          <div className="feat-text">
            <FeatName a={-2.3}>{f.share.name}</FeatName>
            <p>{f.share.text}</p>
          </div>
          <Photo id="share" root={root} c={c} caption={f.captions.share} a={-0.7} />
        </article>
        <div className="feat-small">
          {[f.profiles, f.trash].map((x, i) => (
            <div key={x.name} className="panel" style={tilt(i ? 0.7 : -0.7)}>
              <h3 className="bar-title">{x.name}</h3>
              <p>{x.text}</p>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

function Notes({ step }: { step: Step }) {
  return (
    <div className="notes">
      {__V__ === "b" && <Lines x={0} y={0} />}
      {step.notes!.map((n, i) => (
        <div key={n.label} className="paper-file" style={tilt(i ? 1.1 : -1.3)}>
          <span className="paper-label">{n.label}</span>
          <code className="paper-code">{n.value}</code>
          <span className="paper-sub">{n.sub}</span>
        </div>
      ))}
    </div>
  );
}

function Walkthrough({ c, root }: { c: Copy; root: string }) {
  const steps = c.how.steps;
  const [i, setI] = useState(0);
  const [touched, setTouched] = useState(false);
  const tabs = useRef<(HTMLButtonElement | null)[]>([]);
  const go = (n: number, focusTab = false) => {
    const k = (n + steps.length) % steps.length;
    setI(k);
    setTouched(true);
    if (focusTab) tabs.current[k]?.focus();
  };
  const onKey = (e: KeyboardEvent) => {
    const keys: Record<string, number> = { ArrowRight: i + 1, ArrowDown: i + 1, ArrowLeft: i - 1, ArrowUp: i - 1, Home: 0, End: steps.length - 1 };
    if (e.key in keys) { e.preventDefault(); go(keys[e.key], true); }
  };
  return (
    <section className="section" id="how" aria-labelledby="h-how">
      <div className="wrap">
        <div className="sec-head">
          <Title id="h-how" n={1}>{c.how.title}</Title>
          <p className="sec-lede">{c.how.lede}</p>
        </div>
        <div className="how" data-touched={touched}>
          <div className="tabs" role="tablist" aria-label={c.how.label} onKeyDown={onKey}>
            {steps.map((s, k) => (
              <button
                key={s.id}
                ref={(el) => { tabs.current[k] = el; }}
                role="tab"
                id={`tab-${s.id}`}
                aria-selected={i === k}
                aria-controls={`panel-${s.id}`}
                tabIndex={i === k ? 0 : -1}
                className="tab"
                style={pose(k + 2)}
                onClick={() => go(k)}
              >
                <span><b>{k + 1}</b> {s.name}</span>
              </button>
            ))}
          </div>
          {steps.map((s, k) => (
            <div key={s.id} className="step" role="tabpanel" id={`panel-${s.id}`} aria-labelledby={`tab-${s.id}`} data-active={i === k}>
              <div className={`stage${s.shot ? "" : " stage-notes"}`}>
                {s.shot ? (
                  <>
                    <Cap id={s.shot} root={root} lang={c.lang} sizes="(min-width: 1180px) 56vw, 92vw" box />
                    {shots[s.shot].sample && <span className="stage-sample">{c.sample}</span>}
                  </>
                ) : (
                  <Notes step={s} />
                )}
              </div>
              <div className="step-text">
                <p className="step-count">{c.how.stepOf(k + 1, steps.length)}</p>
                <h3>{s.title}</h3>
                <p>{s.text}</p>
                <div className="step-nav">
                  <button type="button" className="btn btn-smoke" style={pose(k + 3)} onClick={() => go(k - 1)} disabled={k === 0}><span>{c.how.prev}</span></button>
                  <button type="button" className="btn btn-blue" style={pose(k + 5)} onClick={() => go(k + 1)} disabled={k === steps.length - 1}><span>{c.how.next}</span></button>
                </div>
              </div>
            </div>
          ))}
        </div>
        {walkthroughRecording && (
          <figure className="recording">
            <video controls muted playsInline preload="none" poster={`${root}shots/${walkthroughRecording.poster}`} width={walkthroughRecording.width} height={walkthroughRecording.height}>
              <source src={`${root}shots/${walkthroughRecording.src}`} />
            </video>
            <figcaption>{walkthroughRecording.label[c.lang]}</figcaption>
          </figure>
        )}
      </div>
    </section>
  );
}

function Panel({ tilt: a, children }: { tilt: number; children: ReactNode }) {
  return <div className="panel" style={tilt(a)}>{children}</div>;
}

function CopyButton({ text, label, done }: { text: string; label: string; done: string }) {
  const [ok, setOk] = useState(false);
  const t = useRef<number | undefined>(undefined);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      // Clipboard API blocked (insecure origin, permissions): fall back to a selected textarea.
      const ta = document.createElement("textarea");
      ta.value = text; ta.setAttribute("readonly", ""); ta.style.position = "fixed"; ta.style.opacity = "0";
      document.body.appendChild(ta); ta.select();
      const ok = document.execCommand("copy");
      ta.remove();
      if (!ok) return;
    }
    setOk(true);
    window.clearTimeout(t.current);
    t.current = window.setTimeout(() => setOk(false), 2500);
  };
  return (
    <>
      <button type="button" className="btn btn-smoke js-only" style={pose(5)} onClick={copy}><span>{ok ? done : label}</span></button>
      <span className="sr-only" role="status" aria-live="polite">{ok ? done : ""}</span>
    </>
  );
}

function Install({ c }: { c: Copy }) {
  const i = c.install;
  return (
    <section className="section" id="install" aria-labelledby="h-install">
      <div className="wrap">
        <div className="sec-head">
          <Title id="h-install" n={0}>{i.title}</Title>
          <p className="sec-lede">{i.lede}</p>
        </div>
        <p className="message" style={tilt(-0.7)}><span>{i.early}</span></p>
        <div className="os-grid">
          <Panel tilt={-0.7}>
            <h3 className="bar-title">{i.win.name}</h3>
            {i.win.lines.map((l) => <p key={l}>{l}</p>)}
            <div className="dl-row">
              <Btn href={dl(FILES.windows.installer)} n={0}>{i.win.get}</Btn>
              <Btn href={dl(FILES.windows.raw)} tone="smoke" n={2}>{i.win.raw}</Btn>
            </div>
            <p className="file">{FILES.windows.installer}</p>
          </Panel>
          <Panel tilt={0.7}>
            <h3 className="bar-title">{i.linux.name}</h3>
            {i.linux.lines.map((l) => <p key={l}>{l}</p>)}
            <pre className="code" aria-label={i.linux.codeLabel}><code>{i.linux.code}</code></pre>
            <div className="dl-row">
              <Btn href={dl(FILES.linux.installer)} n={4}>{i.linux.get}</Btn>
              <CopyButton text={i.linux.code} label={i.linux.copy} done={i.linux.copied} />
              <Btn href={dl(FILES.linux.raw)} tone="smoke" n={1}>{i.linux.raw}</Btn>
            </div>
            <p className="file">{FILES.linux.installer}</p>
          </Panel>
        </div>
        <p className="aside install-link">{i.link}</p>
      </div>
    </section>
  );
}

function Touches({ c }: { c: Copy }) {
  const t = c.touches;
  return (
    <section className="section" id="privacy" aria-labelledby="h-touch">
      <div className="wrap touch-grid">
        <div>
          <Title id="h-touch" n={1}>{t.title}</Title>
          <p className="lede">{t.lede}</p>
        </div>
        <dl className="touch-list">
          {t.items.map((x) => (
            <div key={x.name}>
              <dt>{x.name}</dt>
              <dd>{x.text}</dd>
            </div>
          ))}
        </dl>
        <div className="paper-note" style={tilt(-0.9)}>
          <h3>{t.undoName}</h3>
          <p>{t.undo}</p>
        </div>
      </div>
    </section>
  );
}

function Faq({ c }: { c: Copy }) {
  return (
    <section className="section" id="faq" aria-labelledby="h-faq">
      <div className="wrap">
        <Title id="h-faq" n={0}>{c.faq.title}</Title>
        <div className="faq">
          {c.faq.items.map((f) => (
            <details key={f.q}>
              <summary>{f.q}</summary>
              <p>{f.a}</p>
            </details>
          ))}
        </div>
      </div>
    </section>
  );
}

function Nav({ c, root }: { c: Copy; root: string }) {
  const href = (l: Lang) => (l === c.lang ? "#top" : l === "en" ? root : `${root}fr/`);
  const remember = (l: string) => () => { try { localStorage.setItem("lang", l); } catch { /* storage may be blocked */ } };
  return (
    <div className="nav">
      <div className="wrap nav-in">
        <a className="brand" href="#top" aria-label="Cursed Apple’s Mods">
          <span className="brand-sym" aria-hidden="true" />
          <span className="brand-word" aria-hidden="true" />
        </a>
        <nav aria-label={c.nav.label} className="nav-links">
          <a href="#features">{c.nav.features}</a>
          <a href="#how">{c.nav.how}</a>
          <a href="#install">{c.nav.install}</a>
          <a href="#faq">{c.nav.faq}</a>
        </nav>
        <div className="nav-end">
          <div className="lang" role="group" aria-label={c.nav.langLabel}>
            {(["en", "fr"] as const).map((l, k) => (
              <a key={l} className="chip chip-lang" style={pose(k + 4)} href={href(l)} hrefLang={l} lang={l} aria-current={c.lang === l ? "true" : undefined} onClick={remember(l)}>
                <span>{l.toUpperCase()}</span>
              </a>
            ))}
          </div>
          <Btn href="#install" n={0}>{c.nav.download}</Btn>
        </div>
      </div>
    </div>
  );
}

function Footer({ c, root }: { c: Copy; root: string }) {
  const f = c.footer;
  return (
    <footer className="footer">
      {__V__ === "b" && <Lines />}
      <div className="wrap footer-in">
        <div className="brand brand-foot" aria-label="Cursed Apple’s Mods" role="img">
          <span className="brand-sym" aria-hidden="true" />
          <span className="brand-word" aria-hidden="true" />
        </div>
        <ul className="foot-links">
          <li><a href={REPO}>{f.github}</a></li>
          <li><a href={RELEASES}>{f.releases}</a></li>
          <li><a href={`${REPO}/blob/master/LICENSE`}>{f.license}</a></li>
          <li><a href={`${REPO}/issues`}>{f.issues}</a></li>
          <li><a href={`${root}fonts-licence.txt`}>{f.fonts}</a></li>
        </ul>
        <p className="unofficial">{f.unofficial}</p>
        <p className="aside">{f.made}</p>
      </div>
    </footer>
  );
}

export function App({ copy: c, root }: { copy: Copy; root: string }) {
  const [platform, setPlatform] = useState<Platform | null>(null);
  useEffect(() => setPlatform(detectPlatform()), []);
  return (
    <div className={`site v-${__V__}`}>
      <a className="skip" href="#main">{c.skip}</a>
      <Nav c={c} root={root} />
      <main id="main">
        <Hero c={c} root={root} platform={platform} />
        <Features c={c} root={root} />
        <Walkthrough c={c} root={root} />
        <Install c={c} />
        <Touches c={c} />
        <Faq c={c} />
      </main>
      <Footer c={c} root={root} />
    </div>
  );
}
