// Landing page motion (ADR 0004), loaded only by /welcome after the vendored GSAP and Lenis.
// Everything runs inside gsap.matchMedia: with reduced motion nothing animates and nothing starts
// hidden. The page's links are plain <a> and forms, so leaving it is a full page load, which ends
// Lenis and every ScrollTrigger with it.
// shortcut: the vendored libraries are typed `any`; add their .d.ts if this file grows past one page.
declare const gsap: any, ScrollTrigger: any, SplitText: any, MotionPathPlugin: any, Lenis: any;

gsap.registerPlugin(ScrollTrigger, SplitText, MotionPathPlugin);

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

  // Undone when reduced motion is switched on; matchMedia reverts the tweens and ScrollTriggers.
  return () => {
    gsap.ticker.remove(tick);
    lenis.destroy();
    title.revert();
  };
});
