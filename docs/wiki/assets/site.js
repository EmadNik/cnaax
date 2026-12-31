/* CNAAX Documentation — site behaviour.
   Vanilla JavaScript, no dependencies. Everything degrades gracefully. */
(() => {
  "use strict";

  const root = document.documentElement;
  const body = document.body;
  const store = {
    get(key) {
      try {
        return window.localStorage.getItem(key);
      } catch (_) {
        return null;
      }
    },
    set(key, value) {
      try {
        window.localStorage.setItem(key, value);
      } catch (_) {
        /* storage may be unavailable */
      }
    },
  };

  const mql = window.matchMedia("(prefers-color-scheme: dark)");

  /* ------------------------------------------------------------------ theme */

  function applyTheme(theme, persist) {
    root.dataset.theme = theme === "dark" ? "dark" : "light";
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute("content", theme === "dark" ? "#080808" : "#FAF0DF");
    if (persist) store.set("cnaax-theme", root.dataset.theme);
  }

  function initTheme() {
    const saved = store.get("cnaax-theme");
    if (saved === "dark" || saved === "light") {
      applyTheme(saved, false);
    } else {
      applyTheme(mql.matches ? "dark" : "light", false);
    }
    mql.addEventListener("change", (event) => {
      if (!store.get("cnaax-theme")) applyTheme(event.matches ? "dark" : "light", false);
    });
  }

  function toggleTheme() {
    applyTheme(root.dataset.theme === "dark" ? "light" : "dark", true);
  }

  /* ------------------------------------------------------------------- nav */

  function initNav() {
    const toggle = document.querySelector("[data-nav-toggle]");
    const sidebar = document.getElementById("sidebar");
    const scrim = document.querySelector("[data-nav-close]");
    if (!toggle || !sidebar) return;

    const close = () => {
      sidebar.classList.remove("is-open");
      toggle.setAttribute("aria-expanded", "false");
      if (scrim) scrim.hidden = true;
      body.style.removeProperty("overflow");
    };

    const open = () => {
      sidebar.classList.add("is-open");
      toggle.setAttribute("aria-expanded", "true");
      if (scrim) scrim.hidden = false;
      body.style.overflow = "hidden";
      const first = sidebar.querySelector("a, button");
      if (first) first.focus({ preventScroll: true });
    };

    toggle.addEventListener("click", () => {
      if (sidebar.classList.contains("is-open")) close();
      else open();
    });

    if (scrim) scrim.addEventListener("click", close);

    sidebar.querySelectorAll("a").forEach((link) => {
      link.addEventListener("click", () => {
        if (window.matchMedia("(max-width: 920px)").matches) close();
      });
    });

    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && sidebar.classList.contains("is-open")) {
        close();
        toggle.focus();
      }
    });

    window.addEventListener("resize", () => {
      if (window.innerWidth > 920) close();
    });
  }

  function initLandingNav() {
    const toggle = document.querySelector("[data-landing-toggle]");
    const panel = document.querySelector("[data-landing-nav]");
    if (!toggle || !panel) return;

    const close = () => {
      panel.hidden = true;
      toggle.setAttribute("aria-expanded", "false");
    };

    toggle.addEventListener("click", () => {
      const next = panel.hidden;
      panel.hidden = !next;
      toggle.setAttribute("aria-expanded", String(next));
    });

    panel.querySelectorAll("a").forEach((link) => link.addEventListener("click", close));
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && !panel.hidden) {
        close();
        toggle.focus();
      }
    });
    window.addEventListener("resize", () => {
      if (window.innerWidth > 1080) close();
    });
  }

  /* ---------------------------------------------------------------- search */

  const searchState = {
    open: false,
    index: [],
    results: [],
    selected: 0,
    trigger: null,
  };

  function normalize(value) {
    return (value || "")
      .toLowerCase()
      .replace(/[\u064B-\u065F\u0670]/g, "")
      .replace(/[\u200c\u200f\u200e]/g, " ")
      .replace(/\s+/g, " ")
      .trim();
  }

  function initSearch() {
    const overlay = document.querySelector("[data-search-overlay]");
    if (!overlay) return;

    const input = overlay.querySelector("[data-search-input]");
    const resultsEl = overlay.querySelector("[data-search-results]");
    if (!input || !resultsEl) return;

    searchState.index = Array.isArray(window.CNAAX_SEARCH) ? window.CNAAX_SEARCH : [];

    const isFa = root.lang === "fa";
    const labels = {
      empty: isFa ? "نتیجه‌ای پیدا نشد." : "No results found.",
      hint: isFa
        ? "برای بستن Esc، برای انتخاب Enter"
        : "Esc to close, Enter to open",
    };

    function close() {
      searchState.open = false;
      overlay.hidden = true;
      body.style.removeProperty("overflow");
      if (searchState.trigger) searchState.trigger.focus({ preventScroll: true });
    }

    function open(trigger) {
      searchState.trigger = trigger || null;
      searchState.open = true;
      overlay.hidden = false;
      body.style.overflow = "hidden";
      input.value = "";
      input.focus();
      render("");
    }

    function score(entry, terms) {
      const title = normalize(entry.title);
      const group = normalize(entry.group);
      const description = normalize(entry.description);
      const headings = normalize((entry.headings || []).join(" "));
      const text = normalize(entry.text);
      let total = 0;
      for (const term of terms) {
        if (!term) continue;
        if (title.startsWith(term)) total += 60;
        else if (title.includes(term)) total += 40;
        if (headings.includes(term)) total += 14;
        if (description.includes(term)) total += 12;
        if (group.includes(term)) total += 6;
        if (text.includes(term)) total += 4;
        if (total === 0) return 0;
      }
      return total;
    }

    function esc(value) {
      return value.replace(/[&<>"']/g, (c) => ({
        "&": "&amp;",
        "<": "&lt;",
        ">": "&gt;",
        '"': "&quot;",
        "'": "&#39;",
      }[c]));
    }

    function highlight(value, terms) {
      let out = esc(value);
      for (const term of terms) {
        if (!term || term.length < 2) continue;
        const safe = term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        out = out.replace(new RegExp(safe, "gi"), (match) => `<mark>${match}</mark>`);
      }
      return out;
    }

    function snippet(entry) {
      const source = entry.description || "";
      return source.length > 150 ? source.slice(0, 147) + "…" : source;
    }

    function render(query) {
      const terms = normalize(query).split(" ").filter(Boolean);
      let results;
      if (terms.length === 0) {
        results = searchState.index
          .filter((entry) => entry.lang === root.lang)
          .slice(0, 8)
          .map((entry) => ({ entry, points: 0 }));
      } else {
        results = searchState.index
          .filter((entry) => entry.lang === root.lang)
          .map((entry) => ({ entry, points: score(entry, terms) }))
          .filter((item) => item.points > 0)
          .sort((a, b) => b.points - a.points)
          .slice(0, 12);
      }

      searchState.results = results;
      searchState.selected = 0;

      if (results.length === 0) {
        resultsEl.innerHTML = `<p class="search-empty">${esc(labels.empty)}</p>`;
        return;
      }

      resultsEl.innerHTML = results
        .map(({ entry }, index) => {
          const selected = index === 0 ? " is-selected" : "";
          const base = body.dataset.searchBase || "";
          return (
            `<a class="search-result${selected}" href="${esc(base + entry.url)}" data-result="${index}">` +
            '<span class="search-result-top">' +
            `<span class="search-result-title">${highlight(entry.title, terms)}</span>` +
            `<span class="search-result-group">${esc(entry.group)}</span>` +
            "</span>" +
            `<span class="search-result-snippet">${highlight(snippet(entry), terms)}</span>` +
            "</a>"
          );
        })
        .join("");
    }

    function paintSelection() {
      resultsEl.querySelectorAll(".search-result").forEach((element, index) => {
        element.classList.toggle("is-selected", index === searchState.selected);
      });
      const active = resultsEl.querySelector(".is-selected");
      if (active) active.scrollIntoView({ block: "nearest" });
    }

    function move(delta) {
      if (searchState.results.length === 0) return;
      const count = searchState.results.length;
      searchState.selected = (searchState.selected + delta + count) % count;
      paintSelection();
    }

    input.addEventListener("input", () => render(input.value));

    input.addEventListener("keydown", (event) => {
      if (event.key === "ArrowDown") {
        event.preventDefault();
        move(1);
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        move(-1);
      } else if (event.key === "Enter") {
        event.preventDefault();
        const picked = resultsEl.querySelector(".is-selected") || resultsEl.querySelector(".search-result");
        if (picked) window.location.href = picked.getAttribute("href");
      }
    });

    resultsEl.addEventListener("mousemove", (event) => {
      const link = event.target.closest("[data-result]");
      if (!link) return;
      const index = Number(link.getAttribute("data-result"));
      if (Number.isFinite(index) && index !== searchState.selected) {
        searchState.selected = index;
        paintSelection();
      }
    });

    overlay.addEventListener("click", (event) => {
      if (event.target === overlay) close();
    });

    const closeBtn = overlay.querySelector("[data-search-close]");
    if (closeBtn) closeBtn.addEventListener("click", close);

    document.querySelectorAll("[data-search-open]").forEach((button) => {
      button.addEventListener("click", () => open(button));
    });

    document.addEventListener("keydown", (event) => {
      const key = event.key.toLowerCase();
      if ((event.metaKey || event.ctrlKey) && key === "k") {
        event.preventDefault();
        if (searchState.open) close();
        else open(document.activeElement);
      } else if (key === "/" && !searchState.open) {
        const tag = (event.target.tagName || "").toLowerCase();
        const typing = tag === "input" || tag === "textarea" || event.target.isContentEditable;
        if (!typing) {
          event.preventDefault();
          open(document.activeElement);
        }
      } else if (event.key === "Escape" && searchState.open) {
        event.preventDefault();
        close();
      }
    });
  }

  /* ------------------------------------------------------------------ copy */

  function initCopy() {
    document.querySelectorAll("[data-copy]").forEach((button) => {
      button.addEventListener("click", async () => {
        const block = button.closest(".code-block");
        const code = block && block.querySelector("code");
        if (!code) return;
        const text = code.innerText;
        try {
          if (navigator.clipboard && window.isSecureContext) {
            await navigator.clipboard.writeText(text);
          } else {
            const area = document.createElement("textarea");
            area.value = text;
            area.setAttribute("readonly", "");
            area.style.position = "fixed";
            area.style.opacity = "0";
            document.body.appendChild(area);
            area.select();
            document.execCommand("copy");
            document.body.removeChild(area);
          }
          button.textContent = root.lang === "fa" ? "کپی شد" : "Copied";
          button.classList.add("is-copied");
          window.setTimeout(() => {
            button.textContent = root.lang === "fa" ? "کپی" : "Copy";
            button.classList.remove("is-copied");
          }, 1800);
        } catch (_) {
          button.textContent = root.lang === "fa" ? "ناموفق" : "Failed";
        }
      });
    });
  }

  /* ------------------------------------------------------------------- toc */

  function initToc() {
    const links = Array.from(document.querySelectorAll(".toc a[href^='#']"));
    if (links.length === 0) return;

    const headings = links
      .map((link) => {
        const id = decodeURIComponent(link.getAttribute("href").slice(1));
        const heading = document.getElementById(id);
        return heading ? { link, heading } : null;
      })
      .filter(Boolean);

    if (headings.length === 0) return;

    let ticking = false;
    const update = () => {
      ticking = false;
      const offset = 120;
      let current = headings[0];
      for (const item of headings) {
        if (item.heading.getBoundingClientRect().top - offset <= 0) current = item;
        else break;
      }
      links.forEach((link) => link.classList.remove("is-active"));
      if (current) current.link.classList.add("is-active");
    };

    const onScroll = () => {
      if (ticking) return;
      ticking = true;
      window.requestAnimationFrame(update);
    };

    window.addEventListener("scroll", onScroll, { passive: true });
    update();
  }

  /* ---------------------------------------------------------- back to top */

  function initBackToTop() {
    const button = document.querySelector("[data-back-to-top]");
    if (!button) return;
    let ticking = false;
    const update = () => {
      ticking = false;
      button.classList.toggle("is-visible", window.scrollY > 720);
    };
    window.addEventListener(
      "scroll",
      () => {
        if (ticking) return;
        ticking = true;
        window.requestAnimationFrame(update);
      },
      { passive: true }
    );
    button.addEventListener("click", () => {
      window.scrollTo({ top: 0, behavior: "smooth" });
      const main = document.getElementById("main");
      if (main) {
        main.setAttribute("tabindex", "-1");
        main.focus({ preventScroll: true });
      }
    });
    update();
  }

  /* ------------------------------------------------------------------ boot */

  function boot() {
    initTheme();

    document.querySelectorAll("[data-theme-toggle]").forEach((button) => {
      button.addEventListener("click", toggleTheme);
    });

    initNav();
    initLandingNav();
    initSearch();
    initCopy();
    initToc();
    initBackToTop();

    // Mark the current page in the sidebar even without aria-current.
    const path = window.location.pathname.split("/").pop() || "index.html";
    document.querySelectorAll(".nav-link").forEach((link) => {
      const href = link.getAttribute("href") || "";
      if (href === path) link.classList.add("is-active");
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", boot, { once: true });
  } else {
    boot();
  }
})();
