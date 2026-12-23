---
status: accepted
---

# GSAP and Lenis on the landing page only

The app animates with CSS alone (docs/design.md Motion). The landing page, `/welcome`, has a different job: it sells CRMS to someone who hasn't signed up, and scroll-driven motion (a headline split into words, a phone call whose phrases travel into the CRM as the page scrolls, Deals moving to Won) is beyond what CSS does well. So `/welcome` loads GSAP 3.15 (with ScrollTrigger and SplitText) and Lenis 1.3, vendored into `assets/vendor/` and served with `asset!`. No other page loads them; the app stays CSS-only.

## Consequences

- About 170 KB of minified script, on the landing page only. No CDN: the files ship with the app, which the Content Security Policy (`script-src 'self'`) needs anyway.
- All motion runs inside `gsap.matchMedia("(prefers-reduced-motion: no-preference)")` in `assets/landing.ts`. With reduced motion, or with no JavaScript, nothing animates and nothing starts hidden.
- The landing page links are plain `<a>` and form posts, so leaving it is a full page load that ends Lenis and every ScrollTrigger. A Topcoat `link` on that page would keep them running, so it needs a cleanup first.
- GSAP is under GreenSock's no-charge Standard License (all plugins included); Lenis is MIT (`assets/vendor/LICENSE-lenis`). Upgrading means replacing the files in `assets/vendor/` from the npm packages.
- `@view-transition { navigation: auto; }` cross-fades full page loads across the whole app, in browsers that support it; it is CSS and needs no library.
