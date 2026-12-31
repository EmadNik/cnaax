#!/usr/bin/env python3
"""Build the CNAAX documentation HTML from Markdown sources.

The site is static: this script only reads the Markdown sources in
docs/wiki and docs/wiki/fa, renders them with Python-Markdown, and writes
the finished HTML next to the sources. It is a maintainer tool, not a
runtime dependency.

Requirements:
    Python 3.9+
    python-markdown (pip install markdown)

Usage:
    python3 docs/wiki/build.py
"""

from __future__ import annotations

import html
import re
import sys
from pathlib import Path

try:
    import markdown
except ImportError:  # pragma: no cover - maintainer feedback
    sys.exit("build.py: python-markdown is required (pip install markdown)")

ROOT = Path(__file__).resolve().parent
SITE = ROOT

# ---------------------------------------------------------------------------
# Page manifest
# ---------------------------------------------------------------------------

PAGES = [
    {
        "slug": "architecture",
        "source": "Architecture.md",
        "title": "Architecture",
        "title_fa": "معماری",
        "desc": "How CNAAX separates policy from mechanism: packages, evaluation order, planning, transactional apply, and the constraints that keep the engine auditable.",
        "desc_fa": "چگونه CNAAX سیاست را از سازوکار جدا می‌کند: بسته‌ها، ترتیب ارزیابی، برنامه‌ریزی، اعمال تراکنشی و محدودیت‌هایی که موتور را قابل ممیزی نگه می‌دارند.",
        "group": "Overview",
        "group_fa": "نمای کلی",
        "order": 1,
    },
    {
        "slug": "install-and-build",
        "source": "Install-and-Build.md",
        "title": "Install & Build",
        "title_fa": "نصب و ساخت",
        "desc": "Build CNAAX from source, install it for a user or the whole system, manage upgrades, and remove it without leaving guesswork behind.",
        "desc_fa": "ساخت CNAAX از کد منبع، نصب برای کاربر یا کل سیستم، مدیریت ارتقا و حذف بدون باقی‌گذاشتن ابهام.",
        "group": "Getting started",
        "group_fa": "شروع",
        "order": 2,
    },
    {
        "slug": "cli-reference",
        "source": "CLI-Reference.md",
        "title": "CLI Reference",
        "title_fa": "مرجع خط فرمان",
        "desc": "Every command, flag, exit code, JSON shape, status vocabulary, and terminal behaviour in CNAAX 1.3.5.",
        "desc_fa": "همه فرمان‌ها، پرچم‌ها، کدهای خروج، ساختارهای JSON، واژگان وضعیت و رفتار ترمینال در CNAAX 1.3.5.",
        "group": "Getting started",
        "group_fa": "شروع",
        "order": 3,
    },
    {
        "slug": "rules-and-handlers",
        "source": "Rules-and-Handlers.md",
        "title": "Rules & Handlers",
        "title_fa": "قواعد و هندلرها",
        "desc": "The rule language, validation rules, check handlers, remediation actions, and the safety metadata that drives every decision.",
        "desc_fa": "زبان قواعد، قواعد اعتبارسنجی، هندلرهای بررسی، کنش‌های اصلاح و فراداده ایمنی که هر تصمیم را هدایت می‌کند.",
        "group": "Core concepts",
        "group_fa": "مفاهیم اصلی",
        "order": 4,
    },
    {
        "slug": "rule-catalog",
        "source": "Rule-Catalog.md",
        "title": "Rule Catalog",
        "title_fa": "فهرست قواعد",
        "desc": "The 12 controls shipped with CNAAX 1.3.5, with severity, risk, role coverage, and remediation status for each.",
        "desc_fa": "۱۲ کنترل همراه CNAAX 1.3.5، با شدت، ریسک، پوشش نقش و وضعیت اصلاح برای هر یک.",
        "group": "Core concepts",
        "group_fa": "مفاهیم اصلی",
        "order": 5,
    },
    {
        "slug": "profiles",
        "source": "Profiles.md",
        "title": "Profiles",
        "title_fa": "پروفایل‌ها",
        "desc": "Named, inheritable rule sets that express an organisation's security intent without changing the engine.",
        "desc_fa": "مجموعه‌های قاعده نام‌دار و ارث‌بر که قصد امنیتی سازمان را بدون تغییر موتور بیان می‌کنند.",
        "group": "Core concepts",
        "group_fa": "مفاهیم اصلی",
        "order": 6,
    },
    {
        "slug": "server-roles",
        "source": "Server-Roles.md",
        "title": "Server Roles",
        "title_fa": "نقش‌های سرور",
        "desc": "How CNAAX uses server purpose to decide whether a control applies, and why unknown roles are rejected.",
        "desc_fa": "چگونه CNAAX از هدف سرور برای تصمیم درباره اعمال یک کنترل استفاده می‌کند و چرا نقش‌های ناشناخته رد می‌شوند.",
        "group": "Core concepts",
        "group_fa": "مفاهیم اصلی",
        "order": 7,
    },
    {
        "slug": "safety-model",
        "source": "Safety-Model.md",
        "title": "Safety Model",
        "title_fa": "مدل ایمنی",
        "desc": "Risk metadata, safe mode, confirmation gates, lockout protection, concurrency control, and the boundaries CNAAX refuses to cross.",
        "desc_fa": "فراداده ریسک، حالت ایمن، دروازه‌های تأیید، محافظت از قفل‌شدن، کنترل هم‌زمانی و مرزهایی که CNAAX از عبور از آن‌ها خودداری می‌کند.",
        "group": "Operations",
        "group_fa": "عملیات",
        "order": 8,
    },
    {
        "slug": "transactions-and-rollback",
        "source": "Transactions-and-Rollback.md",
        "title": "Transactions & Rollback",
        "title_fa": "تراکنش‌ها و بازگردانی",
        "desc": "What CNAAX records before, during, and after a change: transaction IDs, backups, verification, crash safety, and rollback semantics.",
        "desc_fa": "آنچه CNAAX پیش، در طول و پس از یک تغییر ثبت می‌کند: شناسه تراکنش، پشتیبان، تأیید، ایمنی کرش و معنای بازگردانی.",
        "group": "Operations",
        "group_fa": "عملیات",
        "order": 9,
    },
    {
        "slug": "troubleshooting",
        "source": "Troubleshooting.md",
        "title": "Troubleshooting",
        "title_fa": "عیب‌یابی",
        "desc": "A diagnostic guide for role validation, privilege gaps, stale locks, failed transactions, installer errors, and TUI behaviour.",
        "desc_fa": "راهنمای عیب‌یابی برای اعتبارسنجی نقش، شکاف دسترسی، قفل‌های کهنه، تراکنش‌های شکست‌خورده، خطاهای نصب و رفتار TUI.",
        "group": "Operations",
        "group_fa": "عملیات",
        "order": 10,
    },
    {
        "slug": "development",
        "source": "Development.md",
        "title": "Development",
        "title_fa": "توسعه",
        "desc": "Repository layout, build and test workflow, code conventions, extending rules and profiles, and the documentation pipeline.",
        "desc_fa": "چیدمان مخزن، گردش ساخت و تست، قراردادهای کد، گسترش قواعد و پروفایل‌ها و خط لوله مستندات.",
        "group": "Reference",
        "group_fa": "مرجع",
        "order": 11,
    },
    {
        "slug": "faq",
        "source": "FAQ.md",
        "title": "FAQ",
        "title_fa": "پرسش‌های متداول",
        "desc": "Direct answers about scope, privileges, safe mode, profiles, transactions, licensing, and operational limits.",
        "desc_fa": "پاسخ‌های مستقیم درباره دامنه، دسترسی‌ها، حالت ایمن، پروفایل‌ها، تراکنش‌ها، مجوز و محدودیت‌های عملیاتی.",
        "group": "Reference",
        "group_fa": "مرجع",
        "order": 12,
    },
    {
        "slug": "roadmap",
        "source": "Roadmap.md",
        "title": "Roadmap",
        "title_fa": "نقشه راه",
        "desc": "Prioritized coverage opportunities for future CNAAX control work, separated from the shipped 1.3.5 scope.",
        "desc_fa": "فرصت‌های اولویت‌دار پوشش برای کارهای آینده کنترل‌های CNAAX، جدا از دامنه عرضه‌شده ۱٫۳.",
        "group": "Reference",
        "group_fa": "مرجع",
        "order": 13,
    },
    {
        "slug": "glossary",
        "source": "Glossary.md",
        "title": "Glossary",
        "title_fa": "واژه‌نامه",
        "desc": "Precise definitions for the terms used across the CNAAX documentation and output.",
        "desc_fa": "تعاریف دقیق اصطلاحات به‌کاررفته در مستندات و خروجی CNAAX.",
        "group": "Reference",
        "group_fa": "مرجع",
        "order": 14,
    },
    {
        "slug": "licensing",
        "source": "Licensing.md",
        "title": "Licensing",
        "title_fa": "مجوز",
        "desc": "The CNAAX Source License (CSL) 1.0 Draft: permitted non-commercial use, commercial authorization, attribution, trademarks, and contributions.",
        "desc_fa": "مجوز منبع CNAAX (CSL) 1.0 Draft: استفاده غیرتجاری مجاز، اجازه تجاری، انتساب، علائم تجاری و مشارکت‌ها.",
        "group": "Reference",
        "group_fa": "مرجع",
        "order": 15,
    },
]

GROUPS = [
    ("Overview", "نمای کلی", ["architecture"]),
    ("Getting started", "شروع", ["install-and-build", "cli-reference"]),
    ("Core concepts", "مفاهیم اصلی", ["rules-and-handlers", "rule-catalog", "profiles", "server-roles"]),
    ("Operations", "عملیات", ["safety-model", "transactions-and-rollback", "troubleshooting"]),
    ("Reference", "مرجع", ["development", "faq", "roadmap", "glossary", "licensing"]),
]

BY_SLUG = {p["slug"]: p for p in PAGES}

# ---------------------------------------------------------------------------
# Inline icons
# ---------------------------------------------------------------------------

ICONS = {
    "search": '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7"></circle><path d="m20 20-3.5-3.5"></path></svg>',
    "menu": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"></path></svg>',
    "close": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m6 6 12 12M18 6 6 18"></path></svg>',
    "sun": '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"></circle><path d="M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M19.1 4.9l-1.4 1.4M6.3 17.7l-1.4 1.4"></path></svg>',
    "moon": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5Z"></path></svg>',
    "github": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3.3-.4 6.8-1.6 6.8-7.2 0-1.6-.6-2.9-1.5-3.9.2-.4.7-1.9-.1-3.9 0 0-1.2-.4-3.9 1.5a13.4 13.4 0 0 0-7 0C6.6.1 5.4.5 5.4.5c-.8 2-.3 3.5-.1 3.9A5.6 5.6 0 0 0 3.8 8.3c0 5.6 3.5 6.8 6.8 7.2A4.8 4.8 0 0 0 9.5 19v3"></path><path d="M9 19c-3 .9-3-1.5-4.2-1.8"></path></svg>',
    "arrow": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6"></path></svg>',
    "chevron": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m9 6 6 6-6 6"></path></svg>',
    "external": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14 3h7v7M21 3l-9 9M10 5H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5"></path></svg>',
    "shield": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3 4.5 6v5.5c0 4.5 3 8.1 7.5 9.5 4.5-1.4 7.5-5 7.5-9.5V6L12 3Z"></path><path d="m9 12 2 2 4-4"></path></svg>',
    "terminal": '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2"></rect><path d="m7 9 3 3-3 3M13 15h4"></path></svg>',
    "layers": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m12 3 9 5-9 5-9-5 9-5Z"></path><path d="m3 12 9 5 9-5M3 16l9 5 9-5"></path></svg>',
    "scale": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v18M7 21h10M5 7h14M5 7l-3 6a3 3 0 0 0 6 0L5 7Zm14 0-3 6a3 3 0 0 0 6 0l-3-6Z"></path></svg>',
    "rotate": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"></path><path d="M3 3v5h5"></path></svg>',
    "lock": '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="10" width="16" height="11" rx="2"></rect><path d="M8 10V7a4 4 0 0 1 8 0v3"></path></svg>',
    "book": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"></path><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2Z"></path></svg>',
    "code": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m8 6-6 6 6 6M16 6l6 6-6 6"></path></svg>',
    "check": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m4 12 5 5L20 6"></path></svg>',
    "info": '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"></circle><path d="M12 11v5M12 8h.01"></path></svg>',
    "alert": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3 2.5 20h19L12 3Z"></path><path d="M12 9v5M12 17h.01"></path></svg>',
    "clock": '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"></circle><path d="M12 7v5l3 2"></path></svg>',
    "tag": '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 13 11 22l-9-9V3h10l8 8a2.8 2.8 0 0 1 0 2Z"></path><circle cx="7.5" cy="7.5" r="1"></circle></svg>',
}

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def esc(value: str) -> str:
    return html.escape(value, quote=True)


def asset_base(lang: str) -> str:
    return "../assets" if lang == "fa" else "assets"


def doc_base(lang: str) -> str:
    return ""


def home_href(lang: str) -> str:
    return "index.html"


def lang_home_href(lang: str) -> str:
    return "../index.html" if lang == "fa" else "fa/index.html"


def page_href(lang: str, slug: str) -> str:
    return f"{slug}.html"


def lang_page_href(lang: str, slug: str) -> str:
    return f"../{slug}.html" if lang == "fa" else f"fa/{slug}.html"


def strip_source(text: str) -> str:
    """Remove a leading logo/navigation block and an optional H1."""
    text = text.replace("\r\n", "\n")

    # Strip leading raw HTML blocks (legacy Markdown headers).
    lines = text.splitlines()
    while lines and lines[0].strip().startswith("<"):
        # Consume a complete HTML block. Legacy headers end with </p>.
        end = 0
        for i, line in enumerate(lines):
            if "</p>" in line:
                end = i + 1
                break
        if end == 0:
            break
        lines = lines[end:]
        while lines and not lines[0].strip():
            lines.pop(0)
        if lines and lines[0].strip() == "---":
            lines.pop(0)
            while lines and not lines[0].strip():
                lines.pop(0)

    text = "\n".join(lines)

    # Drop the leading H1; the page template renders the title instead.
    text = re.sub(r"\A\s*#\s+[^\n]+\n+", "", text)
    return text.strip() + "\n"


def render_markdown(text: str, lang: str) -> tuple[str, str]:
    counter = {"n": 0}

    def fa_slug(value: str, separator: str) -> str:
        counter["n"] += 1
        return f"section-{counter['n']}"

    config = {
        "toc": {
            "toc_depth": "2-3",
            "permalink": False,
        }
    }
    if lang == "fa":
        config["toc"]["slugify"] = fa_slug

    md = markdown.Markdown(
        extensions=[
            "extra",
            "toc",
            "sane_lists",
            "admonition",
            "attr_list",
            "md_in_html",
        ],
        extension_configs=config,
        output_format="html5",
    )
    body = md.convert(text)
    toc = md.toc
    # Extract the inner list from the generated TOC wrapper.
    match = re.search(r"<div class=\"toc\">\s*(.*?)\s*</div>", toc, re.S)
    toc_inner = match.group(1) if match else ""
    return body, toc_inner


SLUG_BY_SOURCE = {p["source"].lower(): p["slug"] for p in PAGES}
SLUG_BY_SOURCE["index.md"] = "index"


def rewrite_links(body: str, lang: str) -> str:
    """Rewrite Markdown source links to the generated HTML pages."""

    def slug_for(source: str) -> str | None:
        name = source.rsplit("/", 1)[-1].lower()
        if not name.endswith(".md"):
            name += ".md"
        return SLUG_BY_SOURCE.get(name)

    def replace_href(match: re.Match) -> str:
        quote = match.group(1)
        href = match.group(2)
        if href.startswith(("http://", "https://", "mailto:", "tel:", "#", "data:")):
            return match.group(0)
        if href.endswith(".md"):
            base = href[:-3]
            if base.startswith("fa/"):
                slug = slug_for(base[3:])
                if slug:
                    return f"href={quote}fa/{slug}.html{quote}"
            if base.startswith("../"):
                slug = slug_for(base[3:])
                if slug:
                    return f"href={quote}../{slug}.html{quote}"
            slug = slug_for(base)
            if slug:
                if slug == "index":
                    return f"href={quote}index.html{quote}"
                return f"href={quote}{slug}.html{quote}"
        return match.group(0)

    body = re.sub(r"href=(['\"])([^'\"]+)\1", replace_href, body)

    # External links open in a new tab with safe rel attributes.
    def external(match: re.Match) -> str:
        tag = match.group(0)
        if "target=" in tag:
            return tag
        return tag[:-1] + ' target="_blank" rel="noopener noreferrer">'

    body = re.sub(r'<a\b[^>]*href="https?://[^"]+"[^>]*>', external, body)
    return body


def postprocess(body: str, lang: str) -> str:
    # Wrap tables for horizontal scrolling on narrow screens.
    body = re.sub(
        r"(<table>.*?</table>)",
        r'<div class="table-wrap">\1</div>',
        body,
        flags=re.S,
    )

    # Code blocks: add a language label and a copy control.
    def code_block(match: re.Match) -> str:
        attrs = match.group(1)
        code = match.group(2)
        lang_match = re.search(r'class="language-([a-zA-Z0-9_-]+)"', attrs)
        label = lang_match.group(1) if lang_match else "text"
        return (
            f'<div class="code-block" data-lang="{esc(label)}">'
            f'<div class="code-bar"><span class="code-lang">{esc(label)}</span>'
            f'<button class="code-copy" type="button" data-copy>{"کپی" if lang == "fa" else "Copy"}</button></div>'
            f'<pre><code{attrs}>{code}</code></pre></div>'
        )

    body = re.sub(
        r"<pre><code([^>]*)>(.*?)</code></pre>",
        code_block,
        body,
        flags=re.S,
    )

    # Add visible anchor links to h2/h3 headings.
    def anchor(match: re.Match) -> str:
        level = match.group(1)
        attrs = match.group(2)
        inner = match.group(3)
        id_match = re.search(r'id="([^"]+)"', attrs)
        if not id_match:
            return match.group(0)
        anchor_id = id_match.group(1)
        return (
            f'<h{level}{attrs}>{inner}'
            f'<a class="heading-anchor" href="#{anchor_id}" aria-label="Link to this section">#</a>'
            f"</h{level}>"
        )

    body = re.sub(
        r"<h([23])((?:\s+[^>]*)?)>(.*?)</h\1>",
        anchor,
        body,
        flags=re.S,
    )

    # Lazy-load content images and keep alt text meaningful.
    body = re.sub(r"<img\b(?![^>]*\bloading=)", '<img loading="lazy"', body)
    return body


def page_title(p: dict, lang: str) -> str:
    return p["title_fa"] if lang == "fa" else p["title"]


def page_desc(p: dict, lang: str) -> str:
    return p["desc_fa"] if lang == "fa" else p["desc"]


def group_name(p: dict, lang: str) -> str:
    return p["group_fa"] if lang == "fa" else p["group"]


def nav_label(lang: str) -> dict:
    if lang == "fa":
        return {
            "docs": "مستندات",
            "home": "خانه",
            "search": "جستجو",
            "search_hint": "جستجو در مستندات…",
            "menu": "فهرست",
            "language": "English",
            "theme": "تغییر پوسته",
            "github": "مخزن GitHub",
            "prev": "قبلی",
            "next": "بعدی",
            "on_page": "در این صفحه",
            "updated": "نسخه مستندات",
            "read": "زمان مطالعه",
            "min": "دقیقه",
            "license": "مجوز",
            "copyright": "© ۲۰۲۶ پروژه CNAAX. تمام حقوق محفوظ است.",
            "search_empty": "نتیجه‌ای پیدا نشد.",
            "operations": "عملیات",
            "project": "پروژه",
            "tagline": "ممیزی و سخت‌سازی امنیت لینوکس",
            "back_top": "بازگشت به بالا",
            "read": "زمان مطالعه",
            "search_placeholder": "عنوان، مفهوم یا دستور را جستجو کنید",
            "search_help": "برای بستن Esc، برای انتخاب Enter",
            "all_docs": "همه مستندات",
            "open_menu": "باز کردن فهرست",
            "close_menu": "بستن فهرست",
            "skip": "پرش به محتوا",
        }
    return {
        "docs": "Documentation",
        "home": "Home",
        "search": "Search",
        "search_hint": "Search the documentation…",
        "menu": "Menu",
        "language": "فارسی",
        "theme": "Toggle theme",
        "github": "GitHub repository",
        "prev": "Previous",
        "next": "Next",
        "on_page": "On this page",
        "updated": "Documentation version",
        "read": "Read time",
        "min": "min",
        "license": "License",
        "copyright": "© 2026 CNAAX Project. All rights reserved.",
        "search_empty": "No results found.",
        "search_placeholder": "Search titles, concepts, or commands",
        "search_help": "Esc to close, Enter to open",
        "all_docs": "All documentation",
        "open_menu": "Open navigation",
        "close_menu": "Close navigation",
        "skip": "Skip to content",
        "operations": "Operations",
        "project": "Project",
        "tagline": "Linux security audit & hardening",
        "back_top": "Back to top",
        "read": "Read time",
    }


def sidebar(lang: str, active_slug: str) -> str:
    t = nav_label(lang)
    parts = [
        '<div class="sidebar-inner">',
        f'<a class="sidebar-brand" href="{home_href(lang)}" aria-label="CNAAX documentation home">',
        f'<img src="{asset_base(lang)}/cnaax-logo-dark.png" alt="CNAAX" width="1254" height="313" decoding="async">',
        '<span class="brand-version">v1.3.5</span>',
        "</a>",
        f'<button class="sidebar-search" type="button" data-search-open aria-label="{esc(t["search"])}">'
        f'{ICONS["search"]}<span>{esc(t["search"])}</span><kbd>Ctrl K</kbd></button>',
    ]

    for en_group, fa_group, slugs in GROUPS:
        group_label = fa_group if lang == "fa" else en_group
        parts.append(f'<div class="nav-group"><p class="nav-group-title">{esc(group_label)}</p><ul class="nav-list">')
        for slug in slugs:
            p = BY_SLUG[slug]
            label = page_title(p, lang)
            active = " is-active" if slug == active_slug else ""
            current = ' aria-current="page"' if slug == active_slug else ""
            parts.append(
                f'<li><a class="nav-link{active}" href="{page_href(lang, slug)}"{current}>'
                f'<span class="nav-index">{p["order"]:02d}</span>'
                f"<span>{esc(label)}</span></a></li>"
            )
        parts.append("</ul></div>")

    parts.append(
        '<div class="sidebar-foot">'
        f'<a class="sidebar-license" href="{page_href(lang, "licensing")}">'
        f'<span class="license-dot"></span><span>{esc(t["license"])}: CSL 1.0 Draft</span></a>'
        f'<a class="sidebar-github" href="https://github.com/EmadNik/cnaax" target="_blank" rel="noopener noreferrer">'
        f'{ICONS["github"]}<span>GitHub</span></a>'
        "</div>"
    )
    parts.append("</div>")
    return "".join(parts)


def topbar(lang: str, p: dict | None, is_landing: bool = False) -> str:
    t = nav_label(lang)
    if is_landing:
        crumbs = ""
    elif p is not None:
        crumbs = (
            '<nav class="breadcrumbs" aria-label="Breadcrumb">'
            f'<a href="{home_href(lang)}">{esc(t["docs"])}</a>'
            f'{ICONS["chevron"]}'
            f'<span>{esc(page_title(p, lang))}</span>'
            "</nav>"
        )
    else:
        crumbs = ""

    lang_link = lang_home_href(lang)
    if p is not None:
        lang_link = lang_page_href(lang, p["slug"])

    return (
        '<header class="topbar">'
        '<div class="topbar-inner">'
        '<button class="icon-btn topbar-menu" type="button" data-nav-toggle aria-label="Menu" aria-expanded="false">'
        f'{ICONS["menu"]}</button>'
        f'<a class="topbar-brand" href="{home_href(lang)}" aria-label="CNAAX documentation home">'
        f'<img class="logo-on-light" src="{asset_base(lang)}/cnaax-logo.png" alt="CNAAX" width="1254" height="313">'
        f'<img class="logo-on-dark" src="{asset_base(lang)}/cnaax-logo-dark.png" alt="CNAAX" width="1254" height="313">'
        "</a>"
        f"{crumbs}"
        '<div class="topbar-actions">'
        f'<button class="topbar-search" type="button" data-search-open aria-label="{esc(t["search"])}">'
        f'{ICONS["search"]}<span class="search-label">{esc(t["search"])}</span><kbd>Ctrl K</kbd></button>'
        f'<a class="icon-btn lang-switch" href="{lang_link}" hreflang="{"en" if lang == "fa" else "fa"}">'
        f'<span>{esc(t["language"])}</span></a>'
        f'<button class="icon-btn theme-toggle" type="button" data-theme-toggle aria-label="{esc(t["theme"])}">'
        f'<span class="theme-icon theme-icon--light">{ICONS["moon"]}</span>'
        f'<span class="theme-icon theme-icon--dark">{ICONS["sun"]}</span>'
        "</button>"
        f'<a class="icon-btn github-link" href="https://github.com/EmadNik/cnaax" target="_blank" rel="noopener noreferrer" aria-label="{esc(t["github"])}">'
        f'{ICONS["github"]}</a>'
        "</div></div></header>"
    )


def pager(lang: str, p: dict) -> str:
    t = nav_label(lang)
    idx = PAGES.index(p)
    prev_page = PAGES[idx - 1] if idx > 0 else None
    next_page = PAGES[idx + 1] if idx + 1 < len(PAGES) else None
    parts = ['<nav class="pager" aria-label="Documentation pagination">']
    if prev_page:
        parts.append(
            f'<a class="pager-link pager-prev" href="{page_href(lang, prev_page["slug"])}">'
            f'<span class="pager-kicker">{ICONS["arrow"]}{esc(t["prev"])}</span>'
            f'<span class="pager-title">{esc(page_title(prev_page, lang))}</span></a>'
        )
    else:
        parts.append('<span class="pager-link pager-empty"></span>')
    if next_page:
        parts.append(
            f'<a class="pager-link pager-next" href="{page_href(lang, next_page["slug"])}">'
            f'<span class="pager-kicker">{esc(t["next"])}{ICONS["arrow"]}</span>'
            f'<span class="pager-title">{esc(page_title(next_page, lang))}</span></a>'
        )
    else:
        parts.append('<span class="pager-link pager-empty"></span>')
    parts.append("</nav>")
    return "".join(parts)


def footer_docs(lang: str) -> str:
    t = nav_label(lang)
    links = "".join(
        f'<a href="{page_href(lang, s)}">{esc(page_title(BY_SLUG[s], lang))}</a>'
        for s in ["architecture", "install-and-build", "cli-reference", "rules-and-handlers", "rule-catalog"]
    )
    links2 = "".join(
        f'<a href="{page_href(lang, s)}">{esc(page_title(BY_SLUG[s], lang))}</a>'
        for s in ["safety-model", "transactions-and-rollback", "troubleshooting", "development", "licensing"]
    )
    return (
        '<footer class="site-footer">'
        '<div class="footer-inner">'
        '<div class="footer-brand">'
        f'<a href="{home_href(lang)}"><img src="{asset_base(lang)}/cnaax-logo-dark.png" alt="CNAAX" width="1254" height="313"></a>'
        f'<p>{esc(t["copyright"])}</p>'
        f'<p class="footer-license"><a href="{page_href(lang, "licensing")}">CNAAX Source License (CSL) 1.0 Draft</a></p>'
        "</div>"
        f'<div class="footer-col"><p class="footer-title">{esc(t["docs"])}</p>{links}</div>'
        f'<div class="footer-col"><p class="footer-title">{esc(t["operations"])}</p>{links2}</div>'
        f'<div class="footer-col"><p class="footer-title">{esc(t["project"])}</p>'
        '<a href="https://github.com/EmadNik/cnaax" target="_blank" rel="noopener noreferrer">GitHub</a>'
        f'<a href="{page_href(lang, "faq")}">{esc(page_title(BY_SLUG["faq"], lang))}</a>'
        f'<a href="{page_href(lang, "glossary")}">{esc(page_title(BY_SLUG["glossary"], lang))}</a>'
        f'<a href="{page_href(lang, "licensing")}">{esc(t["license"])}</a>'
        "</div></div>"
        f'<div class="footer-bottom"><span>CNAAX 1.3.5</span><span>{esc(t["tagline"])}</span></div>'
        "</footer>"
    )


def search_overlay(lang: str) -> str:
    t = nav_label(lang)
    return (
        '<div class="search-overlay" data-search-overlay hidden>'
        '<div class="search-dialog" role="dialog" aria-modal="true" aria-label="Search">'
        '<div class="search-field">'
        f'{ICONS["search"]}'
        f'<input type="search" data-search-input placeholder="{esc(t["search_placeholder"])}" autocomplete="off" spellcheck="false">'
        f'<button class="search-close" type="button" data-search-close aria-label="Close">{ICONS["close"]}</button>'
        "</div>"
        '<div class="search-results" data-search-results></div>'
        f'<p class="search-help">{esc(t["search_help"])}</p>'
        "</div></div>"
    )


LANDING = {
    "en": {
        "title": "CNAAX — Linux security audit & hardening",
        "desc": "CNAAX 1.3.5 is the first stable release of a structured Linux security engine: YAML-defined controls, role-aware profiles, explicit remediation plans, and transactional apply with verification and rollback.",
        "nav": [
            ("Overview", "#overview"),
            ("Capabilities", "#capabilities"),
            ("Lifecycle", "#lifecycle"),
            ("Documentation", "#docs"),
            ("Licensing", "licensing.html"),
        ],
        "cta": "Open the docs",
        "eyebrow": "CNAAX 1.3.5 · First stable release · Linux security audit & hardening",
        "h1": "Security hardening,<br><em>engineered as a system.</em>",
        "lede": "CNAAX audits Linux hosts against versioned YAML controls, resolves role-aware profiles, plans every remediation explicitly, and applies a small set of guarded changes inside transactions that can be verified and rolled back.",
        "badges": ["12 controls", "9 profiles", "7 roles", "CSL 1.0 Draft"],
        "primary": "Start with the architecture",
        "secondary": "View on GitHub",
        "terminal": [
            ('<span class="t-dim">$</span> <span class="t-cream">cnaax audit --profile standard --role generic-server</span>', ""),
            ("", ""),
            ('<span class="t-line">  ╭─ Security posture ──────────────────────────────╮</span>', ""),
            ('<span class="t-line">  │</span>  <span class="t-ok">80 / 100   GOOD</span>', ""),
            ('<span class="t-line">  │</span>  ██████████████████████████████████████░░░░', ""),
            ('<span class="t-line">  │</span>  <span class="t-dim">coverage 100% (11/11 evaluated)</span>', ""),
            ('<span class="t-line">  │</span>  <span class="t-dim">profile standard   role generic-server</span>', ""),
            ('<span class="t-line">  ╰─────────────────────────────────────────────────╯</span>', ""),
            ("", ""),
            ('  [<span class="t-ok">PASS 8</span>]  [<span class="t-bad">FAIL 3</span>]', ""),
            ("", ""),
            ('  <span class="t-dim">This score is an indicator of evaluated controls only.</span>', ""),
        ],
        "terminal_card_title": "Read-only by default",
        "terminal_card_text": "detect and audit never mutate the host.",
        "stats": [
            ("12", "built-in controls"),
            ("9", "inheritable profiles"),
            ("7", "server roles"),
            ("5", "safe-mode remediations"),
        ],
        "overview_eyebrow": "The model",
        "overview_title": "A security engine,<br>not a script collection.",
        "overview_text": "CNAAX separates observation from decision and decision from mutation. The CLI parses input; the application orchestrates; the engine evaluates, plans, applies, verifies, and rolls back. No layer above the engine makes a safety decision.",
        "workflow_eyebrow": "The lifecycle",
        "workflow_title": "Every change has a before and an after.",
        "workflow": [
            ("Detect", "Inventory the operating system, services, users, firewall, SSH, and mounts into a read-only snapshot."),
            ("Audit", "Evaluate the selected controls and report every outcome, including not-applicable and unsupported states."),
            ("Plan", "Turn findings into typed actions carrying affected paths, risk, warnings, and confirmation requirements."),
            ("Apply", "Filter, confirm, lock, back up, and mutate atomically inside a recorded transaction."),
            ("Verify", "Re-run the check. A failure rolls the item back immediately; history remains inspectable."),
        ],
        "cap_eyebrow": "Capabilities",
        "cap_title": "Built for evidence,<br>not guesswork.",
        "cap_text": "The engine is deliberately narrow. It moves only through handlers it understands, records what it touched, and refuses changes it cannot verify.",
        "cards": [
            ("layers", "Rules as versioned data", "YAML controls with stable IDs, platform and requirement gates, and load-time validation. Extend the catalog without recompiling the engine."),
            ("book", "Profiles that inherit", "Named rule sets resolve deterministically, reject cycles, and fail on unknown references. The all selector audits every loaded control."),
            ("shield", "Roles with boundaries", "Seven server roles decide applicability. Unknown roles are rejected rather than silently weakening a report."),
            ("terminal", "Typed remediation actions", "file_permission, sshd_config, and sysctl actions carry explicit parameters. No shell interpolation and no opaque scripts."),
            ("rotate", "Transactional mutations", "Backups record content, mode, ownership, and SHA-256. Failed items restore immediately and transaction state is saved incrementally."),
            ("code", "Operational surfaces", "A keyboard-driven TUI for inspection, JSON for automation, and a consistent exit-code contract for pipelines."),
        ],
        "docs_eyebrow": "Documentation",
        "docs_title": "An operations manual,<br>end to end.",
        "docs_text": "Fifteen focused pages cover the architecture, the rule and profile model, the safety boundary, transactional apply, the coverage roadmap, and the exact CLI contract.",
        "quick_eyebrow": "Quick start",
        "quick_title": "From clone to first audit.",
        "quick_text": "Build from source, install for the current user or the whole system, then run a read-only audit before considering any change.",
        "quick_notes": [
            ("Rust stable + Cargo", "The engine builds as one Rust crate with locked dependencies and no runtime daemon."),
            ("Audits are read-only", "Only apply and rollback mutate the host; both are transactional."),
            ("Begin with --safe", "Safe mode keeps only low-risk, confirmation-free, rollback-capable items."),
            ("Keep a console", "Always retain out-of-band access before changing SSH authentication."),
        ],
        "license_eyebrow": "Licensing",
        "license_title": "Source-available under CSL 1.0 Draft.",
        "license_text": "Non-commercial use, modification, and distribution are permitted under the CNAAX Source License (CSL) 1.0 Draft. Commercial use requires prior written authorization from the copyright holder. The license text governs in all cases.",
        "license_cta": "Read the license guide",
        "footer_cta": "Security hardening, with an audit trail.",
        "footer_text": "CNAAX is a Linux security audit and hardening engine built around explicit rules, guarded remediation, and honest reporting.",
        "groups": [
            ("Overview", "How the layers, data flow, and transaction model fit together.", ["architecture"]),
            ("Getting started", "Build, install, upgrade, remove, and operate the CLI.", ["install-and-build", "cli-reference"]),
            ("Core concepts", "Rules, handlers, the shipped catalog, profiles, and server roles.", ["rules-and-handlers", "rule-catalog", "profiles", "server-roles"]),
            ("Operations", "The safety boundary, transactions, rollback, and diagnostics.", ["safety-model", "transactions-and-rollback", "troubleshooting"]),
            ("Reference", "Development workflow, answers, coverage roadmap, terminology, and licensing.", ["development", "faq", "roadmap", "glossary", "licensing"]),
        ],
        "footer_project": "Project",
        "footer_docs": "Documentation",
        "footer_license": "License",
    },
    "fa": {
        "title": "CNAAX — ممیزی و سخت‌سازی امنیت لینوکس",
        "desc": "CNAAX 1.3.5 نخستین انتشار پایدار یک موتور ساختاریافته امنیت لینوکس است: کنترل‌های YAML، پروفایل‌های نقش‌آگاه، برنامه‌های اصلاح صریح و اعمال تراکنشی با تأیید و بازگردانی.",
        "nav": [
            ("نمای کلی", "#overview"),
            ("توانمندی‌ها", "#capabilities"),
            ("چرخه", "#lifecycle"),
            ("مستندات", "#docs"),
            ("مجوز", "licensing.html"),
        ],
        "cta": "ورود به مستندات",
        "eyebrow": "CNAAX 1.3.5 · نخستین انتشار پایدار · ممیزی و سخت‌سازی امنیت لینوکس",
        "h1": "سخت‌سازی امنیت،<br><em>مهندسی‌شده به‌مثابه یک سامانه.</em>",
        "lede": "CNAAX میزبان لینوکس را در برابر کنترل‌های نسخه‌دار YAML ممیزی می‌کند، پروفایل‌های نقش‌آگاه را حل می‌کند، هر اصلاح را صریح برنامه‌ریزی می‌کند و مجموعه‌ای محدود از تغییرات محافظت‌شده را درون تراکنش‌هایی اعمال می‌کند که قابل تأیید و بازگردانی هستند.",
        "badges": ["۱۲ کنترل", "۹ پروفایل", "۷ نقش", "CSL 1.0 Draft"],
        "primary": "شروع از معماری",
        "secondary": "مشاهده در GitHub",
        "terminal": [
            ('<span class="t-dim">$</span> <span class="t-cream">cnaax audit --profile standard --role generic-server</span>', ""),
            ("", ""),
            ('<span class="t-line">  ╭─ وضعیت امنیتی ─────────────────────────────────╮</span>', ""),
            ('<span class="t-line">  │</span>  <span class="t-ok">۸۰ / ۱۰۰   خوب</span>', ""),
            ('<span class="t-line">  │</span>  ██████████████████████████████████████░░░░', ""),
            ('<span class="t-line">  │</span>  <span class="t-dim">پوشش ۱۰۰٪ (۱۱/۱۱ ارزیابی‌شده)</span>', ""),
            ('<span class="t-line">  │</span>  <span class="t-dim">پروفایل standard   نقش generic-server</span>', ""),
            ('<span class="t-line">  ╰─────────────────────────────────────────────────╯</span>', ""),
            ("", ""),
            ('  [<span class="t-ok">موفق ۸</span>]  [<span class="t-bad">ناموفق ۳</span>]', ""),
            ("", ""),
            ('  <span class="t-dim">این امتیاز تنها نشانگر کنترل‌های ارزیابی‌شده است.</span>', ""),
        ],
        "terminal_card_title": "به‌طور پیش‌فرض فقط‌خواندنی",
        "terminal_card_text": "detect و audit هرگز میزبان را تغییر نمی‌دهند.",
        "stats": [
            ("۱۲", "کنترل داخلی"),
            ("۹", "پروفایل ارث‌بر"),
            ("۷", "نقش سرور"),
            ("۵", "اصلاح در حالت ایمن"),
        ],
        "overview_eyebrow": "مدل",
        "overview_title": "یک موتور امنیتی،<br>نه مجموعه‌ای از اسکریپت‌ها.",
        "overview_text": "CNAAX مشاهده را از تصمیم و تصمیم را از تغییر جدا می‌کند. خط فرمان ورودی را تجزیه می‌کند؛ برنامه هماهنگی می‌کند؛ موتور ارزیابی، برنامه‌ریزی، اعمال، تأیید و بازگردانی را انجام می‌دهد. هیچ لایه‌ای بالاتر از موتور تصمیم ایمنی نمی‌گیرد.",
        "workflow_eyebrow": "چرخه",
        "workflow_title": "هر تغییر، پیش و پس دارد.",
        "workflow": [
            ("تشخیص", "سیستم‌عامل، سرویس‌ها، کاربران، فایروال، SSH و نقاط اتصال را در یک عکس وضعیت فقط‌خواندنی فهرست می‌کند."),
            ("ممیزی", "کنترل‌های انتخاب‌شده را ارزیابی و هر نتیجه را گزارش می‌کند، از جمله نامرتبط و پشتیبانی‌نشده."),
            ("برنامه", "یافته‌ها را به کنش‌های نوع‌دار با مسیرهای متأثر، ریسک، هشدار و الزام تأیید تبدیل می‌کند."),
            ("اعمال", "فیلتر، تأیید، قفل، پشتیبان‌گیری و تغییر اتمی را درون یک تراکنش ثبت‌شده انجام می‌دهد."),
            ("تأیید", "بررسی را دوباره اجرا می‌کند. شکست، مورد را بی‌درنگ بازگردانی می‌کند و تاریخچه قابل بررسی می‌ماند."),
        ],
        "cap_eyebrow": "توانمندی‌ها",
        "cap_title": "ساخته‌شده برای شواهد،<br>نه گمانه‌زنی.",
        "cap_text": "موتور عامدانه محدود است. تنها از هندلرهایی عبور می‌کند که می‌شناسد، آنچه را لمس کرده ثبت می‌کند و تغییراتی را که نمی‌تواند تأیید کند نمی‌پذیرد.",
        "cards": [
            ("layers", "قواعد به‌مثابه داده نسخه‌دار", "کنترل‌های YAML با شناسه پایدار، دروازه‌های پلتفرم و پیش‌نیاز، و اعتبارسنجی هنگام بارگذاری. کاتالوگ را بدون کامپایل مجدد موتور گسترش دهید."),
            ("book", "پروفایل‌های ارث‌بر", "مجموعه‌های قاعده نام‌دار به‌صورت قطعی حل می‌شوند، چرخه‌ها را رد می‌کنند و در ارجاع ناشناخته شکست می‌خورند. انتخابگر all همه قواعد بارگذاری‌شده را ممیزی می‌کند."),
            ("shield", "نقش‌ها با مرزهای روشن", "هفت نقش سرور درباره اعمال‌پذیری تصمیم می‌گیرند. نقش ناشناخته رد می‌شود تا گزارش به‌طور خاموش ضعیف نشود."),
            ("terminal", "کنش‌های اصلاح نوع‌دار", "کنش‌های file_permission، sshd_config و sysctl پارامترهای صریح دارند. بدون درج پوسته و بدون اسکریپت مبهم."),
            ("rotate", "تغییرات تراکنشی", "پشتیبان‌ها محتوا، مجوز، مالکیت و SHA-256 را ثبت می‌کنند. موارد شکست‌خورده بی‌درنگ بازگردانی می‌شوند و وضعیت تراکنش به‌تدریج ذخیره می‌شود."),
            ("code", "سطوح عملیاتی", "داشبورد TUI برای بررسی، JSON برای خودکارسازی و قرارداد یکسان کد خروج برای خطوط لوله."),
        ],
        "docs_eyebrow": "مستندات",
        "docs_title": "یک راهنمای عملیات،<br>از آغاز تا پایان.",
        "docs_text": "پانزده صفحه دقیق، معماری، مدل قواعد و پروفایل، مرز ایمنی، اعمال تراکنشی، نقشه راه پوشش و قرارداد دقیق خط فرمان را پوشش می‌دهد.",
        "quick_eyebrow": "شروع سریع",
        "quick_title": "از دریافت کد تا نخستین ممیزی.",
        "quick_text": "از منبع بسازید، برای کاربر جاری یا کل سیستم نصب کنید و پیش از هر تغییر، یک ممیزی فقط‌خواندنی اجرا کنید.",
        "quick_notes": [
            ("Rust stable + Cargo", "موتور به‌صورت یک crate Rust با وابستگی‌های قفل‌شده ساخته می‌شود و به سرویس پس‌زمینه نیاز ندارد."),
            ("ممیزی فقط‌خواندنی است", "تنها apply و rollback میزبان را تغییر می‌دهند؛ هر دو تراکنشی هستند."),
            ("با --safe آغاز کنید", "حالت ایمن تنها موارد کم‌ریسک، بدون تأیید و دارای بازگردانی را نگه می‌دارد."),
            ("یک کنسول باز نگه دارید", "پیش از تغییر احراز هویت SSH همیشه دسترسی خارج از باند داشته باشید."),
        ],
        "license_eyebrow": "مجوز",
        "license_title": "منبع در دسترس با مجوز CSL 1.0 Draft.",
        "license_text": "استفاده، تغییر و توزیع غیرتجاری تحت مجوز منبع CNAAX (CSL) 1.0 Draft مجاز است. استفاده تجاری به اجازه کتبی پیشین دارنده حق تکثیر نیاز دارد. در همه موارد، متن مجوز حاکم است.",
        "license_cta": "مطالعه راهنمای مجوز",
        "footer_cta": "سخت‌سازی امنیت، همراه با ردپای ممیزی.",
        "footer_text": "CNAAX یک موتور ممیزی و سخت‌سازی امنیت لینوکس است که پیرامون قواعد صریح، اصلاح محافظت‌شده و گزارش صادقانه ساخته شده است.",
        "groups": [
            ("نمای کلی", "چگونگی پیوند لایه‌ها، جریان داده و مدل تراکنش.", ["architecture"]),
            ("شروع", "ساخت، نصب، ارتقا، حذف و کار با خط فرمان.", ["install-and-build", "cli-reference"]),
            ("مفاهیم اصلی", "قواعد، هندلرها، کاتالوگ داخلی، پروفایل‌ها و نقش‌های سرور.", ["rules-and-handlers", "rule-catalog", "profiles", "server-roles"]),
            ("عملیات", "مرز ایمنی، تراکنش‌ها، بازگردانی و عیب‌یابی.", ["safety-model", "transactions-and-rollback", "troubleshooting"]),
            ("مرجع", "گردش توسعه، پاسخ‌ها، نقشه راه پوشش، واژه‌نامه و مجوز.", ["development", "faq", "roadmap", "glossary", "licensing"]),
        ],
        "footer_project": "پروژه",
        "footer_docs": "مستندات",
        "footer_license": "مجوز",
    },
}


def landing_header(lang: str, t: dict) -> str:
    nav = "".join(f'<a href="{href}">{esc(label)}</a>' for label, href in t["nav"])
    lang_href = "fa/index.html" if lang == "en" else "../index.html"
    assets = "assets" if lang == "en" else "../assets"
    return (
        '<header class="landing-header">'
        '<div class="landing-header-inner">'
        '<button class="icon-btn landing-menu" type="button" data-landing-toggle aria-label="Menu" aria-expanded="false">'
        f'{ICONS["menu"]}</button>'
        f'<a class="landing-brand" href="index.html" aria-label="CNAAX home">'
        f'<img class="logo-on-light" src="{assets}/cnaax-logo.png" alt="CNAAX" width="1254" height="313">'
        f'<img class="logo-on-dark" src="{assets}/cnaax-logo-dark.png" alt="CNAAX" width="1254" height="313">'
        "</a>"
        f'<nav class="landing-nav" aria-label="Primary">{nav}</nav>'
        '<div class="landing-actions">'
        '<button class="icon-btn" type="button" data-search-open aria-label="Search">'
        f'{ICONS["search"]}</button>'
        f'<a class="icon-btn" href="{lang_href}" hreflang="{"fa" if lang == "en" else "en"}">'
        f'<span>{"فارسی" if lang == "en" else "English"}</span></a>'
        '<button class="icon-btn" type="button" data-theme-toggle aria-label="Toggle theme">'
        f'<span class="theme-icon theme-icon--light">{ICONS["moon"]}</span>'
        f'<span class="theme-icon theme-icon--dark">{ICONS["sun"]}</span>'
        "</button>"
        f'<a class="icon-btn github-link" href="https://github.com/EmadNik/cnaax" target="_blank" rel="noopener noreferrer" aria-label="GitHub">{ICONS["github"]}</a>'
        f'<a class="btn btn--primary landing-cta" href="architecture.html">{esc(t["cta"])}</a>'
        "</div>"
        f'<nav class="landing-mobile-nav" data-landing-nav hidden aria-label="Mobile">{nav}'
        f'<a class="btn btn--primary" href="architecture.html">{esc(t["cta"])}</a></nav>'
        "</header>"
    )


def landing_footer(lang: str, t: dict) -> str:
    assets = "assets" if lang == "en" else "../assets"
    first_group = "".join(
        f'<a href="{slug}.html">{esc(page_title(BY_SLUG[slug], lang))}</a>'
        for slug in ["architecture", "install-and-build", "cli-reference"]
    )
    second_group = "".join(
        f'<a href="{slug}.html">{esc(page_title(BY_SLUG[slug], lang))}</a>'
        for slug in ["rules-and-handlers", "rule-catalog", "profiles", "safety-model"]
    )
    tagline = nav_label(lang)["copyright"]
    return (
        '<footer class="site-footer landing-footer">'
        '<div class="footer-inner">'
        '<div class="footer-brand">'
        f'<a href="index.html"><img src="{assets}/cnaax-logo-dark.png" alt="CNAAX" width="1254" height="313"></a>'
        f'<p class="footer-copy">{esc(t["footer_text"])}</p>'
        f'<p>{esc(tagline)}</p>'
        f'<p class="footer-license"><a href="licensing.html">{esc(t["footer_license"])}: CSL 1.0 Draft</a></p>'
        "</div>"
        f'<div class="footer-col"><p class="footer-title">{esc(t["footer_docs"])}</p>{first_group}</div>'
        f'<div class="footer-col"><p class="footer-title">{esc(t["footer_docs"])}</p>{second_group}</div>'
        f'<div class="footer-col"><p class="footer-title">{esc(t["footer_project"])}</p>'
        '<a href="https://github.com/EmadNik/cnaax" target="_blank" rel="noopener noreferrer">GitHub</a>'
        f'<a href="faq.html">{esc(page_title(BY_SLUG["faq"], lang))}</a>'
        f'<a href="glossary.html">{esc(page_title(BY_SLUG["glossary"], lang))}</a>'
        f'<a href="licensing.html">{esc(t["footer_license"])}</a>'
        "</div></div>"
        f'<div class="footer-bottom"><span>CNAAX 1.3.5</span><span>{esc(t["footer_cta"])}</span></div>'
        "</footer>"
    )


def build_landing(lang: str) -> None:
    t = LANDING[lang]
    is_fa = lang == "fa"
    css_assets = "assets" if not is_fa else "../assets"
    skin = "landing" if not is_fa else "landing landing--fa"
    search_base = ""
    stats = "".join(
        f'<div class="stat"><span class="stat-value">{esc(value)}</span>'
        f'<span class="stat-label">{esc(label)}</span></div>'
        for value, label in t["stats"]
    )
    workflow = "".join(
        f'<div class="workflow-step"><span class="workflow-num">{index:02d}</span>'
        f"<h3>{esc(title)}</h3><p>{esc(text)}</p></div>"
        for index, (title, text) in enumerate(t["workflow"], start=1)
    )
    cards = "".join(
        f'<article class="cap-card"><span class="cap-icon">{ICONS[icon]}</span>'
        f"<h3>{esc(title)}</h3><p>{esc(text)}</p></article>"
        for icon, title, text in t["cards"]
    )
    docs = "".join(
        '<div class="doc-group">'
        f'<p class="doc-group-title">{esc(group)}<span>{len(slugs):02d}</span></p><ul>'
        + "".join(
            f'<li><a href="{slug}.html">{esc(page_title(BY_SLUG[slug], lang))}</a></li>'
            for slug in slugs
        )
        + "</ul></div>"
        for group, _desc, slugs in t["groups"]
    )
    notes = "".join(
        f'<div class="quick-note"><span class="quick-note-icon">{ICONS["check"]}</span>'
        f"<div><strong>{esc(title)}</strong><p>{esc(text)}</p></div></div>"
        for title, text in t["quick_notes"]
    )
    groups_meta = "".join(
        f'<div class="doc-group-meta"><h3>{esc(group)}</h3><p>{esc(desc)}</p></div>'
        for group, desc, _slugs in t["groups"]
    )
    terminal = "".join(f"<div>{line}</div>" for line, _ in t["terminal"])
    badges = "".join(f"<span>{esc(badge)}</span>" for badge in t["badges"])

    page = f"""<!doctype html>
<html lang="{lang}" dir="{'rtl' if is_fa else 'ltr'}" data-theme="light">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(t["title"])}</title>
<meta name="description" content="{esc(t["desc"])}">
<meta name="theme-color" content="#FAF0DF">
<meta property="og:title" content="{esc(t["title"])}">
<meta property="og:description" content="{esc(t["desc"])}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="CNAAX">
<link rel="icon" href="{css_assets}/cnaax-logo.png" type="image/png">
<link rel="apple-touch-icon" href="{css_assets}/cnaax-logo.png">
<link rel="canonical" href="{'index.html' if is_fa else 'index.html'}">
<link rel="alternate" hreflang="{'en' if is_fa else 'fa'}" href="{'../index.html' if is_fa else 'fa/index.html'}">
<link rel="stylesheet" href="{css_assets}/site.css">
<script>
(function () {{
  document.documentElement.classList.add("js");
  try {{
    var q = new URLSearchParams(location.search);
    var t = q.get("theme") || localStorage.getItem("cnaax-theme");
    if (t === "dark" || t === "light") document.documentElement.dataset.theme = t;
  }} catch (e) {{}}
}})();
</script>
</head>
<body class="{skin}" data-search-base="{search_base}">
<a class="skip-link" href="#main">{'پرش به محتوا' if is_fa else 'Skip to content'}</a>
{landing_header(lang, t)}
<main id="main">
<section class="hero">
<div class="hero-inner">
<div class="hero-copy">
<p class="hero-eyebrow"><span class="pulse"></span>{esc(t["eyebrow"])}</p>
<h1>{t["h1"]}</h1>
<p class="hero-lede">{esc(t["lede"])}</p>
<div class="hero-badges">{badges}</div>
<div class="hero-cta">
<a class="btn btn--primary" href="architecture.html">{esc(t["primary"])} {ICONS["arrow"]}</a>
<a class="btn" href="https://github.com/EmadNik/cnaax" target="_blank" rel="noopener noreferrer">{ICONS["github"]}{esc(t["secondary"])}</a>
</div>
</div>
<div class="hero-visual">
<div class="hero-terminal" aria-hidden="true">
<div class="terminal-bar"><span class="terminal-dots"><span></span><span></span><span></span></span><span class="terminal-title">cnaax — audit</span></div>
<div class="terminal-body">{terminal}</div>
</div>
<div class="terminal-card">
<span class="terminal-card-badge">{ICONS["shield"]}</span>
<div><strong>{esc(t["terminal_card_title"])}</strong><span>{esc(t["terminal_card_text"])}</span></div>
</div>
</div>
</div>
</section>

<div class="stat-band"><div class="stat-grid">{stats}</div></div>

<section class="section" id="overview">
<div class="wrap">
<div class="section-head">
<div><p class="eyebrow">{ICONS["layers"]}{esc(t["overview_eyebrow"])}</p><h2>{t["overview_title"]}</h2></div>
<p>{esc(t["overview_text"])}</p>
</div>
<div class="workflow" id="lifecycle">{workflow}</div>
</div>
</section>

<section class="section section--paper" id="capabilities">
<div class="wrap">
<div class="section-head">
<div><p class="eyebrow">{ICONS["shield"]}{esc(t["cap_eyebrow"])}</p><h2>{t["cap_title"]}</h2></div>
<p>{esc(t["cap_text"])}</p>
</div>
<div class="cap-grid">{cards}</div>
</div>
</section>

<section class="section" id="docs">
<div class="wrap">
<div class="section-head">
<div><p class="eyebrow">{ICONS["book"]}{esc(t["docs_eyebrow"])}</p><h2>{t["docs_title"]}</h2></div>
<p>{esc(t["docs_text"])}</p>
</div>
<div class="doc-grid">{docs}</div>
</div>
</section>

<section class="section section--paper" id="quickstart">
<div class="wrap">
<div class="section-head">
<div><p class="eyebrow">{ICONS["terminal"]}{esc(t["quick_eyebrow"])}</p><h2>{t["quick_title"]}</h2></div>
<p>{esc(t["quick_text"])}</p>
</div>
<div class="quick-grid">
<div class="quick-code">
<div class="code-block" data-lang="sh">
<div class="code-bar"><span class="code-lang">sh</span><button class="code-copy" type="button" data-copy>{'کپی' if is_fa else 'Copy'}</button></div>
<pre><code class="language-sh">git clone https://github.com/EmadNik/cnaax.git
cd cnaax
make build
make install

cnaax detect
cnaax audit --profile standard --role generic-server
cnaax plan --profile standard --dry-run
sudo cnaax apply --safe</code></pre></div>
</div>
<div class="quick-notes">{notes}</div>
</div>
</div>
</section>

<section class="section" id="licensing">
<div class="wrap">
<div class="license-panel">
<div>
<span class="license-badge"><span class="dot"></span>CSL 1.0 · Draft</span>
<h2>{esc(t["license_title"])}</h2>
<p>{esc(t["license_text"])}</p>
</div>
<a class="btn" href="licensing.html">{esc(t["license_cta"])} {ICONS["arrow"]}</a>
</div>
</div>
</section>
</main>
{landing_footer(lang, t)}
{search_overlay(lang)}
<script src="{css_assets}/search-index.js"></script>
<script src="{css_assets}/site.js"></script>
</body>
</html>
"""
    target = ROOT / ("fa/index.html" if is_fa else "index.html")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(page, encoding="utf-8")
    print(f"wrote {target.relative_to(ROOT)}")


PAGE_TEMPLATE = """<!doctype html>
<html lang="{lang}" dir="{dir}" data-theme="light" data-root="{root}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · CNAAX Documentation</title>
<meta name="description" content="{description}">
<meta name="theme-color" content="#FAF0DF">
<meta property="og:title" content="{title} · CNAAX Documentation">
<meta property="og:description" content="{description}">
<meta property="og:type" content="article">
<meta property="og:site_name" content="CNAAX Documentation">
<link rel="icon" href="{assets}/cnaax-logo.png" type="image/png">
<link rel="apple-touch-icon" href="{assets}/cnaax-logo.png">
<link rel="stylesheet" href="{assets}/site.css">
<script>
(function () {{
  document.documentElement.classList.add("js");
  try {{
    var q = new URLSearchParams(location.search);
    var t = q.get("theme") || localStorage.getItem("cnaax-theme");
    if (t === "dark" || t === "light") document.documentElement.dataset.theme = t;
  }} catch (e) {{}}
}})();
</script>
</head>
<body class="docs-page" data-search-base="">
<a class="skip-link" href="#main">{skip}</a>
{topbar}
<div class="docs-shell">
<aside class="sidebar" id="sidebar" aria-label="Documentation navigation">
{sidebar}
</aside>
<div class="sidebar-scrim" data-nav-close hidden></div>
<main id="main" class="docs-main">
<div class="docs-container">
<header class="page-header">
<p class="eyebrow">{group_icon}<span>{group}</span><span class="eyebrow-sep">/</span><span>{section_number}</span></p>
<h1>{title}</h1>
<p class="page-lede">{description}</p>
<div class="page-meta">
<span>@@ICON_CLOCK@@{read}</span>
<span>@@ICON_TAG@@v1.3.5</span>
<span>@@ICON_SHIELD@@CSL 1.0 Draft</span>
</div>
</header>
<div class="content-grid">
<article class="prose" id="content">
{body}
</article>
<aside class="toc" aria-label="{on_page}">
<div class="toc-inner">
<p class="toc-title">{on_page}</p>
{toc}
<a class="toc-top" href="#main">{back_top}</a>
</div>
</aside>
</div>
{pager}
</div>
{footer}
</main>
</div>
{search}
<button class="back-to-top" type="button" data-back-to-top aria-label="Back to top">@@ICON_ARROW@@</button>
<script src="{assets}/search-index.js"></script>
<script src="{assets}/site.js"></script>
</body>
</html>
"""


def build_page(p: dict, lang: str) -> None:
    source_file = SITE / ("fa" if lang == "fa" else "") / p["source"]
    if not source_file.exists():
        raise FileNotFoundError(source_file)

    raw = source_file.read_text(encoding="utf-8")
    raw = strip_source(raw)
    body, toc = render_markdown(raw, lang)
    body = rewrite_links(body, lang)
    body = postprocess(body, lang)

    title = page_title(p, lang)
    desc = page_desc(p, lang)
    group = group_name(p, lang)
    t = nav_label(lang)
    words = len(re.sub(r"<[^>]+>", " ", body).split())
    read_min = max(2, round(words / 220))

    if lang == "fa":
        read = f"{read_min} دقیقه مطالعه"
    else:
        read = f"{read_min} min read"

    group_icon = {
        "Overview": ICONS["layers"],
        "Getting started": ICONS["terminal"],
        "Core concepts": ICONS["book"],
        "Operations": ICONS["shield"],
        "Reference": ICONS["code"],
    }.get(p["group"], ICONS["book"])

    out = PAGE_TEMPLATE.format(
        lang=lang,
        dir="rtl" if lang == "fa" else "ltr",
        root=".." if lang == "fa" else ".",
        assets=asset_base(lang),
        title=esc(title),
        description=esc(desc),
        skip=esc(t["skip"]),
        topbar=topbar(lang, p),
        sidebar=sidebar(lang, p["slug"]),
        group=esc(group),
        group_icon=group_icon,
        section_number=f'{p["order"]:02d}',
        read=esc(read),
        on_page=esc(t["on_page"]),
        body=body,
        toc=toc or f'<p class="toc-empty">—</p>',
        pager=pager(lang, p),
        footer=footer_docs(lang),
        search=search_overlay(lang),
        back_top=esc(t["back_top"]),
    )

    out = (
        out.replace("@@ICON_CLOCK@@", ICONS["clock"])
        .replace("@@ICON_TAG@@", ICONS["tag"])
        .replace("@@ICON_SHIELD@@", ICONS["shield"])
        .replace("@@ICON_ARROW@@", ICONS["arrow"])
    )

    target = SITE / ("fa" if lang == "fa" else "") / f"{p['slug']}.html"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(out, encoding="utf-8")
    print(f"wrote {target.relative_to(SITE)}")


def build_search_index() -> None:
    entries = []
    for p in PAGES:
        for lang in ("en", "fa"):
            source_file = SITE / ("fa" if lang == "fa" else "") / p["source"]
            raw = strip_source(source_file.read_text(encoding="utf-8"))
            body, _ = render_markdown(raw, lang)
            body = rewrite_links(body, lang)
            plain = re.sub(r"<[^>]+>", " ", body)
            plain = re.sub(r"\s+", " ", plain).strip()
            headings = re.findall(r"<h[23][^>]*>(.*?)</h[23]>", body, flags=re.S)
            headings = [re.sub(r"<[^>]+>", "", h).strip() for h in headings]
            entries.append(
                {
                    "lang": lang,
                    "title": page_title(p, lang),
                    "group": group_name(p, lang),
                    "url": f"{p['slug']}.html",
                    "description": page_desc(p, lang),
                    "headings": headings,
                    "text": plain[:4000],
                }
            )

    import json

    payload = json.dumps(entries, ensure_ascii=False, separators=(",", ":"))
    out = f"/* Generated by build.py. */\nwindow.CNAAX_SEARCH = {payload};\n"
    target = SITE / "assets" / "search-index.js"
    target.write_text(out, encoding="utf-8")
    print(f"wrote {target.relative_to(SITE)} ({len(entries)} entries)")


def main() -> None:
    for p in PAGES:
        build_page(p, "en")
        build_page(p, "fa")
    build_search_index()
    build_landing("en")
    build_landing("fa")


if __name__ == "__main__":
    main()
