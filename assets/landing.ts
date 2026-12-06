// Landing page motion (ADR 0004), loaded only by /welcome after the vendored GSAP and Lenis.
// Everything runs inside gsap.matchMedia: with reduced motion nothing animates and nothing starts
// hidden. The page's links are plain <a> and forms, so leaving it is a full page load, which ends
// Lenis and every ScrollTrigger with it.
// shortcut: the vendored libraries are typed `any`; add their .d.ts if this file grows past one page.
declare const gsap: any, ScrollTrigger: any, SplitText: any, MotionPathPlugin: any, Lenis: any;

gsap.registerPlugin(ScrollTrigger, SplitText, MotionPathPlugin);

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"];
// Win Probability bar cells and their classes, as segment_bar in src/app/companies.rs renders them.
const CELLS = 17;
const CELL = "h-[10px] min-w-px flex-1 rounded-[1px]";

const money = (n: number) => Math.round(n).toLocaleString("en-US");
const parseMoney = (s: string | null) => Number((s ?? "").replace(/[^0-9]/g, ""));
const pick = <T>(items: T[]): T => items[Math.floor(Math.random() * items.length)] as T;

function crmsWinBar(meter: Element, percent: number): void {
  const filled = Math.round((percent / 100) * CELLS);
  const red = Math.floor(filled / 3);
  const amber = Math.ceil(filled / 3);
  meter.setAttribute("aria-valuenow", String(percent));
  [...meter.children].forEach((cell, i) => {
    const tone = i >= filled ? "bg-track" : i < red ? "bg-danger" : i < red + amber ? "bg-warning" : "bg-success";
    cell.className = `${tone} ${CELL}`;
  });
}

function crmsLiveTable(preview: HTMLElement): void {
  const rows = () => [...preview.querySelectorAll<HTMLElement>("[role=row]")].filter((r) => r.querySelector("[role=meter]"));
  const cells = (row: Element) => row.querySelectorAll<HTMLElement>(":scope > [role=cell]");
  const pipelineText = (row: Element) => cells(row)[4]?.querySelector("span")?.lastChild ?? null;
  const footer = (label: string) => [...preview.querySelectorAll("span")].find((s) => s.nextElementSibling?.textContent === label);
  const total = footer("Pipeline Value");
  const average = footer("avg Win Probability");
  const lastLabel = (row: Element) => cells(row)[7]?.querySelector("span")?.lastChild ?? null;
  // New Activities reuse the labels already in the table ("Demo", "Pricing", "QBR Call").
  const labels = [...new Set(rows().map((r) => lastLabel(r)?.textContent?.trim() ?? ""))].filter(Boolean);

  let visible = false;
  ScrollTrigger.create({ trigger: preview, onToggle: (self: { isActive: boolean }) => (visible = self.isActive) });

  const step = () => {
    gsap.delayedCall(gsap.utils.random(2.8, 4.6), step);
    if (!visible || document.hidden) return;
    // Rows near the top, which are on screen even in the short mobile preview; never the first,
    // so a raise can move it.
    const row = pick(rows().slice(1, 8));
    if (!row) return;
    const [, , , , pipeCell, winCell, trendCell, lastCell] = cells(row);

    // The row tints, then fades back over a second.
    row.style.transitionDuration = "1200ms";
    row.setAttribute("data-active", "");
    gsap.delayedCall(0.9, () => row.removeAttribute("data-active"));
    gsap.delayedCall(2.2, () => (row.style.transitionDuration = ""));

    // A new Activity today.
    const date = lastCell?.querySelector(".tabular-nums");
    const kind = lastLabel(row);
    if (date && kind && lastCell) {
      const today = new Date();
      date.textContent = `${MONTHS[today.getMonth()]} ${today.getDate()}`;
      kind.textContent = pick(labels);
      gsap.from(lastCell.querySelector("span"), { autoAlpha: 0, y: 4, duration: 0.4, ease: "power3.out" });
    }

    // Activity Trend: the bars shift left and a new day comes in on the right.
    const bars = [...(trendCell?.querySelectorAll<HTMLElement>("span > span") ?? [])];
    const heights = bars.map((b) => parseFloat(b.style.height) || 1);
    heights.push(gsap.utils.random(8, 14, 1));
    bars.forEach((bar, i) => gsap.to(bar, { height: heights[i + 1], duration: 0.5, ease: "power3.out" }));

    if (Math.random() < 0.6) {
      // A Deal grows: Pipeline Value counts up, and the row passes any it now outvalues.
      const text = pipelineText(row);
      if (!text) return;
      const from = parseMoney(text.textContent);
      const to = from + Math.round((from * gsap.utils.random(0.06, 0.18)) / 1000) * 1000;
      const count = { v: from };
      gsap.to(count, { v: to, duration: 0.9, ease: "power2.out", onUpdate: () => (text.textContent = money(count.v)) });
      if (total) {
        const sum = { v: parseMoney(total.textContent) };
        gsap.to(sum, { v: sum.v + (to - from), duration: 0.9, ease: "power2.out", onUpdate: () => (total.textContent = `$ ${money(sum.v)}`) });
      }
      gsap.delayedCall(1, () => crmsRise(row, to));
    } else {
      // A Deal moves a Phase on: Win Probability ticks up and its bar follows.
      const meter = winCell?.querySelector("[role=meter]");
      const label = winCell?.querySelector(".text-right");
      if (!meter || !label) return;
      const from = Number(meter.getAttribute("aria-valuenow"));
      const to = Math.min(95, from + Math.round(gsap.utils.random(2, 7)));
      const count = { v: from };
      gsap.to(count, {
        v: to,
        duration: 0.9,
        ease: "power2.out",
        onUpdate: () => {
          label.textContent = `${Math.round(count.v)}%`;
          crmsWinBar(meter, Math.round(count.v));
          if (average) {
            const all = rows().map((r) => Number(r.querySelector("[role=meter]")?.getAttribute("aria-valuenow")));
            average.textContent = `${Math.floor(all.reduce((a, b) => a + b, 0) / all.length)}%`;
          }
        },
      });
    }
  };

  // Moves the row up past every row with a lower Pipeline Value, sliding it and the rows it passes.
  const crmsRise = (row: HTMLElement, value: number) => {
    const all = rows();
    let target = row;
    for (let prev = all[all.indexOf(row) - 1]; prev && parseMoney(pipelineText(prev)?.textContent ?? "") < value; prev = all[all.indexOf(prev) - 1]) {
      target = prev;
    }
    if (target === row) return;
    const before = new Map(all.map((r) => [r, r.getBoundingClientRect().top]));
    target.before(row);
    row.style.zIndex = "1";
    for (const r of all) {
      const dy = (before.get(r) ?? 0) - r.getBoundingClientRect().top;
      if (dy) gsap.from(r, { y: dy, duration: 0.7, ease: "power3.inOut", clearProps: "transform" });
    }
    gsap.delayedCall(0.7, () => (row.style.zIndex = ""));
  };

  gsap.delayedCall(1.5, step);
}

gsap.matchMedia().add("(prefers-reduced-motion: no-preference)", () => {
  // Smooth scrolling, driven by GSAP's ticker so ScrollTrigger reads the same scroll position.
  const lenis = new Lenis({ autoRaf: false });
  lenis.on("scroll", ScrollTrigger.update);
  const tick = (time: number) => lenis.raf(time * 1000);
  gsap.ticker.add(tick);
  gsap.ticker.lagSmoothing(0);

  // The headline rises in word by word, then the lead, actions and demo note.
  const title = SplitText.create("[data-hero-title]", { type: "words", mask: "words" });
  gsap
    .timeline({ defaults: { ease: "power3.out" } })
    .from(title.words, { yPercent: 100, duration: 0.8, stagger: 0.05 })
    .from("[data-hero-rest] > *", { y: 12, autoAlpha: 0, duration: 0.5, stagger: 0.08 }, "-=0.5");

  // The product preview settles into place as it scrolls up.
  gsap.from("[data-preview]", {
    y: 48,
    scale: 0.97,
    autoAlpha: 0,
    ease: "none",
    scrollTrigger: { trigger: "[data-preview]", start: "top bottom", end: "top 65%", scrub: true },
  });

  // Each group of cards, facts or questions comes in once, the first time it is reached.
  for (const group of gsap.utils.toArray("[data-reveal]")) {
    gsap.from(group.children, {
      y: 24,
      autoAlpha: 0,
      duration: 0.6,
      stagger: 0.08,
      ease: "power3.out",
      scrollTrigger: { trigger: group, start: "top 85%", once: true },
    });
  }

  // A Deal travels its Phases to Won, only while the card is on screen.
  gsap.to("[data-deal-dot]", {
    motionPath: { path: "[data-deal-path]", align: "[data-deal-path]", alignOrigin: [0.5, 0.5] },
    duration: 3,
    ease: "power1.inOut",
    repeat: -1,
    repeatDelay: 1.2,
    scrollTrigger: { trigger: "[data-deal-path]", toggleActions: "play pause resume pause" },
  });

  // The preview acts like a teammate is working in it: every few seconds one Company gets a new
  // Activity, its Pipeline Value or Win Probability rises, and a row that passes the one above
  // slides up (the table is sorted by Pipeline Value). Browser-only: nothing is saved.
  const preview = document.querySelector<HTMLElement>("[data-preview]");
  if (preview) crmsLiveTable(preview);

  // Undone when reduced motion is switched on; matchMedia reverts the tweens and ScrollTriggers.
  return () => {
    gsap.ticker.remove(tick);
    lenis.destroy();
    title.revert();
  };
});
