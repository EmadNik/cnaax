/* CNAAX Wiki — language, theme, and small enhancements.
   Vanilla JS, no dependencies. Everything degrades gracefully without it. */
(() => {
  "use strict";

  const root = document.documentElement;
  const LANG_KEY = "cnaax-wiki-lang";
  const THEME_KEY = "cnaax-wiki-theme";
  const TITLES = {
    en: "CNAAX Wiki · Security Audit & Hardening",
    fa: "ویکی CNAAX · ممیزی و سخت‌سازی امنیت",
  };

  const store = {
    get(key) {
      try { return window.localStorage.getItem(key); } catch (_) { return null; }
    },
    set(key, value) {
      try { window.localStorage.setItem(key, value); } catch (_) { /* ignore */ }
    },
  };

  /* ---------------------------------------------------------------- language */

  function applyLang(lang, persist) {
    const next = lang === "fa" ? "fa" : "en";
    root.dataset.lang = next;
    root.lang = next;
    root.dir = next === "fa" ? "rtl" : "ltr";
    document.title = TITLES[next];

    // Cards and buttons point at the matching language page.
    document.querySelectorAll("[data-href-en]").forEach((el) => {
      const href = next === "fa" ? el.dataset.hrefFa : el.dataset.hrefEn;
      if (href) el.setAttribute("href", href);
    });

    const toggle = document.querySelector("[data-lang-toggle]");
    if (toggle) {
      toggle.setAttribute("aria-pressed", String(next === "fa"));
      toggle.setAttribute(
        "aria-label",
        next === "fa" ? "Switch to English" : "Switch to Persian"
      );
    }

    if (persist) store.set(LANG_KEY, next);
  }

  function initLang() {
    const params = new URLSearchParams(window.location.search);
    const fromQuery = params.get("lang");
    const saved = store.get(LANG_KEY);
    const initial =
      fromQuery === "fa" || fromQuery === "en"
        ? fromQuery
        : saved === "fa" || saved === "en"
          ? saved
          : "en";
    applyLang(initial, false);

    const toggle = document.querySelector("[data-lang-toggle]");
    if (toggle) {
      toggle.addEventListener("click", () => {
        applyLang(root.dataset.lang === "fa" ? "en" : "fa", true);
      });
    }
  }

  /* ------------------------------------------------------------------- theme */

  function applyTheme(theme, persist) {
    const next = theme === "night" ? "night" : "cream";
    root.dataset.theme = next;
    if (persist) store.set(THEME_KEY, next);

    document.querySelectorAll("[data-theme-toggle]").forEach((btn) => {
      btn.setAttribute("aria-pressed", String(next === "night"));
      btn.setAttribute(
        "aria-label",
        next === "night" ? "Switch to cream theme" : "Switch to night theme"
      );
    });
  }

  function initTheme() {
    const params = new URLSearchParams(window.location.search);
    const fromQuery = params.get("theme");
    const saved = store.get(THEME_KEY);
    const initial =
      fromQuery === "night" || fromQuery === "cream"
        ? fromQuery
        : saved === "night"
          ? "night"
          : "cream";
    applyTheme(initial, false);

    document.querySelectorAll("[data-theme-toggle]").forEach((btn) => {
      btn.addEventListener("click", () => {
        applyTheme(root.dataset.theme === "night" ? "cream" : "night", true);
      });
    });
  }

  /* -------------------------------------------------------------- mobile nav */

  function initNav() {
    const toggle = document.querySelector("[data-nav-toggle]");
    const nav = document.getElementById("site-nav");
    if (!toggle || !nav) return;

    toggle.addEventListener("click", () => {
      const open = nav.classList.toggle("is-open");
      toggle.setAttribute("aria-expanded", String(open));
    });

    nav.querySelectorAll("a").forEach((link) => {
      link.addEventListener("click", () => {
        nav.classList.remove("is-open");
        toggle.setAttribute("aria-expanded", "false");
      });
    });
  }

  /* --------------------------------------------------------- copy code blocks */

  function initCopy() {
    document.querySelectorAll("[data-copy]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const target = document.getElementById(btn.dataset.copy);
        if (!target) return;
        const text = target.innerText.replace(/\u00a0/g, " ");
        try {
          await navigator.clipboard.writeText(text);
        } catch (_) {
          const area = document.createElement("textarea");
          area.value = text;
          area.setAttribute("readonly", "");
          area.style.position = "fixed";
          area.style.opacity = "0";
          document.body.appendChild(area);
          area.select();
          try { document.execCommand("copy"); } catch (_) { /* ignore */ }
          area.remove();
        }
        const oldHTML = btn.innerHTML;
        btn.textContent = root.dataset.lang === "fa" ? "کپی شد" : "Copied";
        window.setTimeout(() => { btn.innerHTML = oldHTML; }, 1400);
      });
    });
  }

  /* ----------------------------------------------------------------- reveal */

  function initReveal() {
    const items = document.querySelectorAll(".reveal");
    if (!items.length) return;

    if (!("IntersectionObserver" in window)) {
      items.forEach((el) => el.classList.add("is-visible"));
      return;
    }

    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          entry.target.classList.add("is-visible");
          io.unobserve(entry.target);
        });
      },
      { rootMargin: "0px 0px -8% 0px", threshold: 0.08 }
    );
    items.forEach((el, i) => {
      el.style.transitionDelay = `${Math.min(i % 6, 5) * 55}ms`;
      io.observe(el);
    });

    // Safety net: if the observer never fires (headless renderers, unusual
    // layouts), never leave content stranded at opacity 0.
    window.setTimeout(() => {
      if (document.querySelector(".reveal.is-visible")) return;
      items.forEach((el) => el.classList.add("is-visible"));
    }, 1800);
  }

  /* -------------------------------------------------------------------- year */

  function initYear() {
    const years = document.querySelectorAll("[data-year]");
    const year = String(new Date().getFullYear());
    years.forEach((el) => { el.textContent = year; });
  }

  /* -------------------------------------------------------------------- init */

  initLang();
  initTheme();
  initNav();
  initCopy();
  initReveal();
  initYear();
})();
