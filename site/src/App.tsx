import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type ReactNode } from "react";
import { FILES, RELEASES, REPO, dl, type Copy, type Step } from "./content";
import { shots, walkthroughRecording, type Lang, type Shot } from "./shots";

// Same seven angles as Theme.poses in the app (ui/theme.slint).
const POSES = [-2, -1.4, -2.6, -1, -1.8, 1.2, -2.3];
const pose = (n: number): CSSProperties => ({ ["--a" as string]: `${POSES[Math.abs(n) % 7]}deg` });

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

function Title({ as: Tag = "h2", n = 0, children, id }: { as?: "h1" | "h2"; n?: number; children: ReactNode; id?: string }) {
  return (
    <Tag className="title-tag" id={id} style={{ ["--a" as string]: n % 2 ? "1.2deg" : "-2.5deg" }}>
      <span>{children}</span>
    </Tag>
  );
}

function Img({ shot, root, sizes, eager, lang }: { shot: Shot; root: string; sizes: string; eager?: boolean; lang: Lang }) {
  const biggest = Math.max(...shot.widths);
  const src = (w: number) => `${root}shots/${shot.name}-${w}.webp`;
  return (
    <img
      src={src(biggest)}
      srcSet={shot.widths.map((w) => `${src(w)} ${w}w`).join(", ")}
      sizes={sizes}
      width={shot.width}
      height={shot.height}
      alt={shot.alt[lang]}
      loading={eager ? "eager" : "lazy"}
      decoding="async"
    />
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

function Photo({ shot, root, sizes, caption, tilt = -0.8, eager, sampleNote, lang }: { shot: Shot; root: string; sizes: string; caption: string; tilt?: number; eager?: boolean; sampleNote: string; lang: Lang }) {
  return (
    <figure className="photo" style={{ ["--a" as string]: `${tilt}deg` }}>
      <Img shot={shot} root={root} sizes={sizes} eager={eager} lang={lang} />
      <figcaption>
        {caption}
        {shot.sample && <span className="sample"> {sampleNote}</span>}
      </figcaption>
    </figure>
  );
}

function Hero({ c, root, platform }: { c: Copy; root: string; platform: Platform | null }) {
  const win = <Btn key="w" href={dl(FILES.windows.installer)} tone={platform === "linux" ? "smoke" : "blue"} n={0}>{c.dlWindows}</Btn>;
  const lin = <Btn key="l" href={dl(FILES.linux.installer)} tone={platform === "windows" ? "smoke" : "blue"} n={4}>{c.dlLinux}</Btn>;
  const order = platform === "linux" ? [lin, win] : [win, lin];
  return (
    <header className="hero" id="top">
      <Lines />
      <div className="wrap hero-grid">
        <div className="hero-copy">
          <Title as="h1">{c.hero.title}</Title>
          <p className="lede">{c.hero.lede}</p>
          {platform === "phone" ? (
            <p className="note" role="note">{c.hero.phone}</p>
          ) : (
            <div className="dl-row">
              {order}
            </div>
          )}
          <p className="small">
            {platform === "windows" || platform === "linux" ? `${c.hero.suggested}. ` : ""}
            {platform === "mac" ? `${c.hero.noMac} ` : ""}
            <a href={RELEASES}>{c.hero.releases}</a>
          </p>
          <p className="small early">{c.hero.early}</p>
        </div>
        <div className="hero-shot">
          <Photo shot={shots.mymods} root={root} sizes="(min-width: 1000px) 56vw, 92vw" caption={c.hero.caption} sampleNote={c.sample} lang={c.lang} eager />
        </div>
      </div>
    </header>
  );
}

function Features({ c, root }: { c: Copy; root: string }) {
  return (
    <section className="section" id="features" aria-labelledby="h-features">
      <div className="wrap">
        <Title id="h-features">{c.features.title}</Title>
        <div className="features-grid">
        <ul className="feature-list">
          {c.features.items.map((f, i) => (
            <li key={f.name}>
              <h3 className="chip" style={pose(i + 1)}><span>{f.name}</span></h3>
              <p>{f.text}</p>
            </li>
          ))}
        </ul>
        <div className="features-shot">
          <Photo shot={shots.hero} root={root} sizes="(min-width: 1000px) 36vw, 92vw" caption={c.features.caption} sampleNote={c.sample} lang={c.lang} tilt={1} />
        </div>
        </div>
      </div>
    </section>
  );
}

function Panel({ tilt, children }: { tilt: number; children: ReactNode }) {
  return <div className="panel" style={{ ["--a" as string]: `${tilt}deg` }}>{children}</div>;
}

function Walkthrough({ c, root }: { c: Copy; root: string }) {
  const steps = c.how.steps;
  const [i, setI] = useState(0);
  const [touched, setTouched] = useState(false);
  const tabs = useRef<(HTMLButtonElement | null)[]>([]);
  const go = (n: number, focus = false) => {
    const k = (n + steps.length) % steps.length;
    setI(k);
    setTouched(true);
    if (focus) tabs.current[k]?.focus();
  };
  const onKey = (e: KeyboardEvent) => {
    const keys: Record<string, number> = { ArrowRight: i + 1, ArrowDown: i + 1, ArrowLeft: i - 1, ArrowUp: i - 1, Home: 0, End: steps.length - 1 };
    if (e.key in keys) { e.preventDefault(); go(keys[e.key], true); }
  };
  return (
    <section className="section" id="how" aria-labelledby="h-how">
      <div className="wrap">
        <Title id="h-how" n={1}>{c.how.title}</Title>
        <p className="lede">{c.how.lede}</p>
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
          <div className="stage-col">
            {steps.map((s, k) => (
              <StepPanel key={s.id} s={s} k={k} active={i === k} c={c} root={root} onPrev={() => go(k - 1, false)} onNext={() => go(k + 1, false)} total={steps.length} />
            ))}
          </div>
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

function StepPanel({ s, k, active, c, root, onPrev, onNext, total }: { s: Step; k: number; active: boolean; c: Copy; root: string; onPrev: () => void; onNext: () => void; total: number }) {
  const shot = s.shot ? shots[s.shot] : null;
  return (
    <div className="step" role="tabpanel" id={`panel-${s.id}`} aria-labelledby={`tab-${s.id}`} data-active={active}>
      <div className="stage" data-kind={shot ? "shot" : "note"}>
        {shot ? (
          <div className="stage-pic" style={{ aspectRatio: `${shot.width} / ${shot.height}` }}>
            <Img shot={shot} root={root} sizes="(min-width: 1000px) 60vw, 92vw" lang={c.lang} />
            {s.focus && (
              <span className="focus" style={{ left: `${s.focus.x}%`, top: `${s.focus.y}%`, width: `${s.focus.w}%`, height: `${s.focus.h}%` }} />
            )}
            {shot.sample && <span className="stage-sample">{c.sample}</span>}
          </div>
        ) : (
          <>
          <Lines x={0} y={0} />
          <div className="note-card">
            {s.note!.map((n) => (
              <div key={n.value} className="paper-file">
                {n.label && <span className="paper-label">{n.label}</span>}
                <code className="paper-code">{n.value}</code>
              </div>
            ))}
          </div>
          </>
        )}
      </div>
      <div className="step-text">
        <p className="step-count">{c.how.stepOf(k + 1, total)}</p>
        <h3>{s.title}</h3>
        <p>{s.text}</p>
        <div className="step-nav">
          <button type="button" className="btn btn-smoke" style={pose(k + 3)} onClick={onPrev} disabled={k === 0}><span>{c.how.prev}</span></button>
          <button type="button" className="btn btn-blue" style={pose(k + 5)} onClick={onNext} disabled={k === total - 1}><span>{c.how.next}</span></button>
        </div>
      </div>
    </div>
  );
}

function Twin({ c, root }: { c: Copy; root: string }) {
  return (
    <section className="section" id="tune" aria-labelledby="h-twin">
      <div className="wrap">
        <Title id="h-twin" n={0}>{c.twin.title}</Title>
        <div className="twin">
          <Panel tilt={-0.7}>
            <h3 className="bar-title">{c.twin.fps.name}</h3>
            <div className="twin-pic"><Img shot={shots.fps} root={root} sizes="(min-width: 900px) 40vw, 86vw" lang={c.lang} /></div>
            <p>{c.twin.fps.text}</p>
            {shots.fps.sample && <p className="small">{c.sample}</p>}
          </Panel>
          <Panel tilt={0.7}>
            <h3 className="bar-title">{c.twin.share.name}</h3>
            <div className="twin-pic"><Img shot={shots.share} root={root} sizes="(min-width: 900px) 40vw, 86vw" lang={c.lang} /></div>
            <p>{c.twin.share.text}</p>
            {shots.share.sample && <p className="small">{c.sample}</p>}
          </Panel>
        </div>
      </div>
    </section>
  );
}

function Message({ children }: { children: ReactNode }) {
  return <p className="message" style={{ ["--a" as string]: "-0.7deg" }}><span>{children}</span></p>;
}

function Install({ c }: { c: Copy }) {
  const i = c.install;
  return (
    <section className="section" id="install" aria-labelledby="h-install">
      <div className="wrap">
        <Title id="h-install" n={1}>{i.title}</Title>
        <Message>{i.early}</Message>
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
            <pre className="code" tabIndex={0}><code>{i.linux.code}</code></pre>
            <div className="dl-row">
              <Btn href={dl(FILES.linux.installer)} n={4}>{i.linux.get}</Btn>
              <Btn href={dl(FILES.linux.raw)} tone="smoke" n={1}>{i.linux.raw}</Btn>
            </div>
            <p className="file">{FILES.linux.installer}</p>
          </Panel>
        </div>
        <p className="small">{i.mdm}</p>
      </div>
    </section>
  );
}

function Touches({ c }: { c: Copy }) {
  const t = c.touches;
  return (
    <section className="section" id="privacy" aria-labelledby="h-touch">
      <div className="wrap">
        <Title id="h-touch" n={0}>{t.title}</Title>
        <p className="lede">{t.lede}</p>
        <dl className="touch-list">
          {t.items.map((x) => (
            <div key={x.name}>
              <dt>{x.name}</dt>
              <dd>{x.text}</dd>
            </div>
          ))}
        </dl>
        <div className="paper-note" style={{ ["--a" as string]: "-0.7deg" }}>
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
        <Title id="h-faq" n={1}>{c.faq.title}</Title>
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
  const other = c.lang === "en" ? "fr" : "en";
  const href = (l: "en" | "fr") => (l === "en" ? (c.lang === "en" ? "#top" : root) : c.lang === "fr" ? "#top" : `${root}fr/`);
  const remember = (l: string) => () => { try { localStorage.setItem("lang", l); } catch { /* storage may be blocked */ } };
  return (
    <div className="nav">
      <div className="wrap nav-in">
        <a className="brand" href="#top" aria-label="Cursed Apple's Mods">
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
      <Lines />
      <div className="wrap footer-in">
        <div className="brand brand-foot" aria-label="Cursed Apple's Mods" role="img">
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
        <p className="small">{f.made}</p>
      </div>
    </footer>
  );
}

export function App({ copy: c, root }: { copy: Copy; root: string }) {
  const [platform, setPlatform] = useState<Platform | null>(null);
  useEffect(() => setPlatform(detectPlatform()), []);
  return (
    <>
      <a className="skip" href="#main">{c.skip}</a>
      <Nav c={c} root={root} />
      <main id="main">
        <Hero c={c} root={root} platform={platform} />
        <Features c={c} root={root} />
        <Walkthrough c={c} root={root} />
        <Twin c={c} root={root} />
        <Install c={c} />
        <Touches c={c} />
        <Faq c={c} />
      </main>
      <Footer c={c} root={root} />
    </>
  );
}
