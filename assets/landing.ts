// Landing page motion (ADR 0004), loaded only by /welcome after the vendored GSAP and Lenis.
// Everything runs inside gsap.matchMedia: with reduced motion nothing animates and nothing starts
// hidden. The page's links are plain <a> and forms, so leaving it is a full page load, which ends
// Lenis and every ScrollTrigger with it.
// shortcut: the vendored libraries are typed `any`; add their .d.ts if this file grows past one page.
declare const gsap: any, ScrollTrigger: any, SplitText: any, Lenis: any;

gsap.registerPlugin(ScrollTrigger, SplitText);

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

// The visit as a Deal: the header's meter climbs with the scroll, through the Phases to Won.
function crmsVisit(): () => void {
  const visit = document.querySelector<HTMLElement>("[data-visit]");
  const meter = visit?.querySelector("[role=meter]");
  const phase = visit?.querySelector("[data-visit-phase]");
  const percent = visit?.querySelector("[data-visit-percent]");
  if (!visit || !meter || !phase || !percent) return () => {};
  visit.hidden = false;
  ScrollTrigger.create({
    start: 0,
    end: "max",
    onUpdate: (self: { progress: number }) => {
      const p = Math.round(self.progress * 100);
      percent.textContent = `${p}%`;
      phase.textContent = p >= 99 ? "Won" : p >= 66 ? "Procurement" : p >= 33 ? "Evaluation" : "Discovery";
      crmsWinBar(meter, p);
    },
  });
  return () => (visit.hidden = true);
}

// The sample Call, held still while it scrolls: the transcript lights up word by word, and each
// phrase CRMS keeps travels to its field. Undoing it leaves the finished record.
function crmsCall(scene: HTMLElement): () => void {
  const lines = SplitText.create(scene.querySelectorAll("[data-line]"), { type: "words" });
  const status = scene.querySelector<HTMLElement>("[data-status]");
  const done = status?.textContent ?? "";
  const clones: HTMLElement[] = [];
  const tl = gsap.timeline({
    defaults: { ease: "none" },
    scrollTrigger: {
      trigger: scene,
      start: () => `top ${document.querySelector("[data-header]")?.clientHeight ?? 0}`,
      end: "+=220%",
      pin: true,
      scrub: 0.6,
      invalidateOnRefresh: true,
      onUpdate: (self: { progress: number }) => {
        if (status) status.textContent = self.progress > 0.92 ? done : "Received";
      },
    },
  });
  if (status) status.textContent = "Received";
  // Where `el` sits inside the scene, whatever the scroll.
  const at = (el: Element) => {
    const box = el.getBoundingClientRect();
    const from = scene.getBoundingClientRect();
    return { x: box.left - from.left, y: box.top - from.top, h: box.height };
  };
  for (const line of scene.querySelectorAll("[data-line]")) {
    tl.from(line.querySelectorAll("div, span:not(:has(*))"), { opacity: 0.3, duration: 0.3, stagger: 0.12 }, ">-0.1");
    for (const mark of line.querySelectorAll<HTMLElement>("[data-take]")) {
      const field = scene.querySelector<HTMLElement>(`[data-field="${mark.dataset.take}"]`);
      if (!field) continue;
      const clone = document.createElement("span");
      clone.textContent = field.textContent;
      clone.setAttribute("aria-hidden", "true");
      clone.className = "bg-background text-foreground shadow-overlay pointer-events-none absolute top-0 left-0 z-10 origin-top-left rounded-md px-1.5 py-1 leading-none whitespace-nowrap opacity-0";
      scene.append(clone);
      clones.push(clone);
      const big = parseFloat(getComputedStyle(mark).fontSize) / parseFloat(getComputedStyle(clone).fontSize);
      tl.from(mark, { backgroundColor: "transparent", duration: 0.3 }, ">-0.1")
        .set(clone, { x: () => at(mark).x, y: () => at(mark).y, scale: big })
        .to(clone, { opacity: 1, duration: 0.1 })
        // Sideways and down on different curves, so it swings into place.
        .to(clone, { x: () => at(field).x - 6, scale: 1, duration: 1, ease: "power2.inOut" })
        .to(clone, { y: () => at(field).y - 4, duration: 1, ease: "power3.in" }, "<")
        .from(field, { opacity: 0, duration: 0.1 })
        .to(clone, { opacity: 0, duration: 0.15 }, "<");
    }
  }
  tl.to({}, { duration: 1 });
  return () => {
    for (const clone of clones) clone.remove();
    if (status) status.textContent = done;
    lines.revert();
  };
}

// Once the board is reached, the marked Deals go to Won one after another. Each leaves the open
// and weighted Forecast and joins Won, at its full value.
function crmsBoard(board: HTMLElement): void {
  const column = (name: string) => board.querySelector<HTMLElement>(`[data-column="${name}"]`);
  const from = column("Procurement");
  const won = column("Won");
  const list = won?.querySelector("ul");
  if (!from || !won || !list) return;
  const roll = (el: Element | null, by: number, prefix = "") => {
    if (!el) return;
    const n = { v: parseMoney(el.textContent) };
    gsap.to(n, { v: n.v + by, duration: 0.9, ease: "power2.out", onUpdate: () => (el.textContent = prefix + money(n.v)) });
  };
  const figure = (key: string) => board.querySelector(`[data-forecast="${key}"]`);
  const move = (card: HTMLElement) => {
    const value = Number(card.dataset.value);
    const moved = [...from.querySelectorAll<HTMLElement>("li"), ...list.querySelectorAll<HTMLElement>("li")];
    const before = new Map(moved.map((el) => [el, el.getBoundingClientRect()]));
    list.prepend(card);
    for (const el of moved) {
      const was = before.get(el);
      const now = el.getBoundingClientRect();
      if (!was) continue;
      const mine = el === card;
      gsap.from(el, {
        x: was.left - now.left,
        y: was.top - now.top,
        duration: mine ? 0.9 : 0.6,
        ease: "power3.inOut",
        clearProps: "transform,zIndex",
        ...(mine ? { zIndex: 10, position: "relative" } : {}),
      });
    }
    roll(from.querySelector("[data-count]"), -1);
    roll(won.querySelector("[data-count]"), 1);
    roll(from.querySelector("[data-sum]"), -value, "$");
    roll(won.querySelector("[data-sum]"), value, "$");
    roll(figure("open"), -value, "$");
    roll(figure("weighted"), (-value * Number(card.dataset.win)) / 100, "$");
    roll(figure("won"), value, "$");
  };
  const cards = [...from.querySelectorAll<HTMLElement>('[data-mover="1"]')];
  ScrollTrigger.create({
    trigger: board,
    start: "top 55%",
    once: true,
    onEnter: () => cards.forEach((card, i) => gsap.delayedCall(0.5 + i * 1.5, () => move(card))),
  });
}

const media = gsap.matchMedia();
media.add("(prefers-reduced-motion: no-preference)", () => {
  // Smooth scrolling, driven by GSAP's ticker so ScrollTrigger reads the same scroll position.
  const lenis = new Lenis({ autoRaf: false });
  lenis.on("scroll", ScrollTrigger.update);
  const tick = (time: number) => lenis.raf(time * 1000);
  gsap.ticker.add(tick);
  gsap.ticker.lagSmoothing(0);

  // The headline rises in word by word, then the lead and actions, then the table under them.
  const title = SplitText.create("[data-hero-title]", { type: "words", mask: "words" });
  gsap
    .timeline({ defaults: { ease: "power4.out" } })
    .from(title.words, { yPercent: 110, duration: 1.1, stagger: 0.07 })
    .from("[data-hero-rest] > *", { y: 16, autoAlpha: 0, duration: 0.7, stagger: 0.08 }, "-=0.8")
    .from("[data-preview]", { y: 160, autoAlpha: 0, duration: 1.2 }, "<");

  const preview = document.querySelector<HTMLElement>("[data-preview]");
  // The preview acts like a teammate is working in it: every few seconds one Company gets a new
  // Activity, its Pipeline Value or Win Probability rises, and a row that passes the one above
  // slides up (the table is sorted by Pipeline Value). Browser-only: nothing is saved.
  if (preview) crmsLiveTable(preview);

  const board = document.querySelector<HTMLElement>("[data-board]");
  if (board) crmsBoard(board);

  // Each Owner's bar grows to the Pipeline Value they carry.
  gsap.from("[data-bar]", {
    scaleX: 0,
    duration: 1.1,
    stagger: 0.07,
    ease: "power4.out",
    scrollTrigger: { trigger: "[data-book]", start: "top 75%", once: true },
  });

  return () => {
    gsap.ticker.remove(tick);
    lenis.destroy();
    title.revert();
  };
});

// Pinned, so only where the transcript and the record sit side by side. Added before the triggers
// below it, which then count the scroll it adds.
media.add("(prefers-reduced-motion: no-preference) and (min-width: 1024px) and (min-height: 700px)", () => {
  const scene = document.querySelector<HTMLElement>("[data-call]");
  return scene ? crmsCall(scene) : undefined;
});

media.add("(prefers-reduced-motion: no-preference)", () => {
  // The closing meter fills as the page ends, in step with the one in the header.
  gsap.from("[data-meter] > *", {
    scaleY: 0.06,
    opacity: 0.25,
    stagger: 0.05,
    ease: "none",
    scrollTrigger: { trigger: "[data-close]", start: "top 60%", end: "max", scrub: 0.4 },
  });
  return crmsVisit();
});
