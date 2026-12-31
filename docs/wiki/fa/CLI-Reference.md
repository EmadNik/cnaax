# مرجع خط فرمان

خط فرمان CNAAX یک رابط نازک و قابل پیش‌بینی روی موتور است. هر فرمان یا میزبان
را مشاهده می‌کند، یا داده قواعد را بازرسی می‌کند، یا یک تراکنش ثبت‌شده انجام
می‌دهد. حالت پنهان و فراخوانی شبکه‌ای وجود ندارد.

```text
cnaax <command> [flags] [positional arguments]
```

پرچم‌ها از یک تجزیه‌گر کوچک (یک یا دو خط تیره، `--flag=value` یا
`--flag value`) استفاده می‌کنند و باید **پیش از** آرگومان‌های موقعیتی بیایند:
`cnaax rollback --json <id>`، نه `cnaax rollback <id> --json`. آرگومان موقعیتی
اضافی با خطا رد می‌شود، نه اینکه نادیده گرفته شود.

## فرمان‌ها

| فرمان | تغییر میزبان | هدف |
|-------|--------------|-----|
| `cnaax detect` | خیر | جمع‌آوری و چاپ عکس وضعیت سیستم. |
| `cnaax audit` | خیر | ارزیابی قواعد انتخاب‌شده و گزارش همه وضعیت‌ها. |
| `cnaax verify` | خیر | معادل `audit`؛ برای تأیید پس از تغییر. |
| `cnaax plan` | خیر | ساخت و چاپ برنامه اصلاح برای نتایج `FAIL` و `WARN`. |
| `cnaax apply` | بله | اجرای موارد تأییدشده برنامه درون یک تراکنش. |
| `cnaax history` | خیر | فهرست تراکنش‌های ثبت‌شده، از قدیمی به جدید. |
| `cnaax show <id>` | خیر | چاپ یک تراکنش با جزئیات. |
| `cnaax rollback <id>` | بله | بازگردانی پشتیبان‌های تراکنش و حذف فایل‌های ایجادشده. |
| `cnaax rules list` | خیر | فهرست قواعد بارگذاری‌شده. |
| `cnaax rules validate` | خیر | اعتبارسنجی و بارگذاری درخت قواعد. |
| `cnaax profile list` | خیر | فهرست پروفایل‌های بارگذاری‌شده. |
| `cnaax profile validate` | خیر | حل هر پروفایل و بررسی همه ارجاع‌های قاعده. |
| `cnaax tui` | خیر | باز کردن داشبورد تعاملی. |
| `cnaax version` | خیر | چاپ رشته نسخه. |
| `cnaax help` | خیر | چاپ راهنما. |

`version` و `help` زمینه برنامه نمی‌سازند؛ حتی وقتی پوشه وضعیت قابل نوشتن نیست
کار می‌کنند. `rules` و `profile` وقتی زیرفرمان داده نشود به `list` برمی‌گردند.

### گردش کار فقط‌خواندنی

```sh
cnaax detect
cnaax audit --profile standard --role web-server
cnaax plan --profile standard --role web-server --dry-run
```

`detect`، `audit`، `plan`، `history`، `show`، فرمان‌های list/validate و TUI هرگز
پیکربندی میزبان را تغییر نمی‌دهند. `plan --dry-run` و `apply --dry-run` هم
تغییری نمی‌دهند؛ `apply --dry-run` قفل را کوتاه می‌گیرد اما تراکنشی ذخیره
نمی‌کند.

### گردش کار ممتاز

```sh
sudo cnaax audit --profile strict --role generic-server
sudo cnaax plan --profile strict --yes --dry-run
sudo cnaax apply --profile strict --safe
sudo cnaax history
sudo cnaax show <transaction-id>
sudo cnaax rollback <transaction-id>
```

`apply` تنها فرمانی است که وضعیت تراکنش می‌سازد. آن را با دسترسی کافی برای
فایل‌ها و سرویس‌های هدف اجرا کنید. اجرا به‌عنوان کاربر عادی وضعیت را زیر پوشه
XDG کاربر می‌نویسد و معمولاً روی فایل‌های سیستمی با خطای مجوز شکست می‌خورد؛ این
یک خطای مجوز مورد انتظار است، نه موفقیت خاموش.

## پرچم‌ها

| پرچم | فرمان‌ها | معنا |
|------|----------|------|
| `--rules DIR` | همه فرمان‌های برنامه | پوشه قواعد. پیش‌فرض `$CNAAX_RULES_DIR`، `./rules` یا پوشه داده نصب‌شده. |
| `--profiles DIR` | همه فرمان‌های برنامه | پوشه پروفایل‌ها. همان الگوی حل. |
| `--profile NAME` | audit، verify، plan، apply، tui | پروفایل برای حل. پیش‌فرض `standard`؛ `all` همه قواعد بارگذاری‌شده را انتخاب می‌کند. |
| `--role ROLE` | audit، verify، plan، apply، tui | نقش سرور. پیش‌فرض `generic-server`؛ پیش از ارزیابی در برابر هفت نقش شناخته‌شده اعتبارسنجی می‌شود. |
| `--json` | detect، audit، verify، plan، history، show، rules list، profile list | خروجی ماشین‌خوان. هرگز رنگی نیست. |
| `--no-color` | همه فرمان‌ها | غیرفعال کردن styling ANSI برای این اجرا. |
| `--dry-run` | plan، apply | چاپ برنامه بدون تغییر. `plan` آن را به‌عنوان برچسب پیش‌نمایش می‌پذیرد؛ `apply --dry-run` تراکنشی ذخیره نمی‌کند. |
| `--safe` | apply | نگه‌داشتن فقط موارد پذیرفته‌شده توسط فیلتر ایمنی مرکزی. |
| `--yes` | apply | رد کردن تأیید تعاملی برای مواردی که اجازه می‌دهند. |
| `--exit-code` | audit، verify | خروج با `1` وقتی هر نتیجه‌ای `FAIL` است. رفتار پیش‌فرض ممیزی همچنان خروج `0` است. |
| `--fail-on POLICY` | audit، verify | خروج با `1` وقتی نتیجه‌ای با `POLICY` مطابقت دارد. اگر هر دو پرچم داده شوند، `--fail-on` بر `--exit-code` اولویت دارد. |

`--json` برای همه فرمان‌ها توسط تجزیه‌گر پذیرفته می‌شود، اما فقط فرمان‌های
فهرست‌شده سند ساخت‌یافته تولید می‌کنند. `apply` و `rollback` خلاصه تراکنش را
رندر می‌کنند؛ نتیجه ساخت‌یافته آن‌ها با `show` و `history` در دسترس است.

### حالت ایمن

`--safe` توسط `filterSafe` در لایه برنامه ارزیابی می‌شود. یک مورد فقط وقتی
نگه داشته می‌شود که **همه** شرایط زیر برقرار باشند:

- حداقل یک کنش داشته باشد؛
- `change_risk` قاعده `LOW` باشد؛
- `lockout_risk` بررسی `LOW` یا تنظیم‌نشده باشد؛
- `confirmation_required` برابر false باشد؛
- `rollback_available` برابر true باشد.

در کاتالوگ عرضه‌شده این مجموعه شامل `CNAAX-FS-001`، `CNAAX-FS-002`،
`CNAAX-SUDO-001`، `CNAAX-SSH-003` و `CNAAX-SSH-004` است. قواعد با ریسک تغییر
یا ریسک قفل بالاتر و قواعد بدون اصلاح کنار گذاشته می‌شوند. حالت ایمن یک فیلتر
محافظه‌کارانه است، نه بیانیه انطباق.

## کدهای خروج

| کد | معنا |
|----|------|
| `0` | موفقیت. یک ممیزی با یافته‌های `FAIL` هم `0` برمی‌گرداند؛ یافته‌ها خروجی‌اند، نه خطای فرایند. |
| `1` | خطای زمان اجرا یا کاربرد: نقش نامعتبر، پروفایل ناشناخته، داده ناخوانا، فرمان ناشناخته، زیرفرمان ناشناخته، آرگومان موقعیتی اضافی، شناسه تراکنش نامعتبر، تراکنش شکست‌خورده، شکست بازگردانی. |
| `2` | خطای فراخوانی: بدون فرمان، `<transaction-id>` گمشده، یا شکست تجزیه پرچم. |

این تفکیک برای خودکارسازی اهمیت دارد. به‌طور پیش‌فرض، `0` یعنی عملیات درخواستی
تا پایان اجرا شد. یعنی میزبان قبول شد، نه. برای تصمیم درباره وضعیت،
`summary.fail`، `summary.warn` یا آرایه `results` را تجزیه کنید.

### سیاست‌های `--fail-on`

`--fail-on` اختیاری است و روی `audit` و `verify` اعمال می‌شود. نتیجه منطبق
پس از چاپ گزارش، کد خروج را `1` می‌کند؛ خود گزارش تغییری نمی‌کند.

| نام‌های جایگزین | خروج `1` وقتی هر نتیجه‌ای |
|------------------|----------------------------|
| `fail`، `failure` | `FAIL` باشد |
| `warn`، `warning` | `FAIL` یا `WARN` باشد |
| `error` | `FAIL`، `WARN` یا `ERROR` باشد |
| `unsupported` | `FAIL`، `WARN`، `ERROR` یا `UNSUPPORTED` باشد |
| `skipped`، `skip` | `FAIL`، `WARN`، `ERROR`، `UNSUPPORTED` یا `SKIPPED` باشد |
| `not-applicable`، `not_applicable`، `na`، `any` | هر وضعیتی غیر از `PASS` باشد |
| `info`، `low`، `medium`، `high`، `critical` | `FAIL`/`WARN` با شدت حداقل همان رتبه باشد |

رتبه شدت `INFO` < `LOW` < `MEDIUM` < `HIGH` < `CRITICAL` است. تطبیق وضعیت
وضعیت‌های با نگرانی بالاتر را نیز در بر می‌گیرد. مقدار نامعتبر یا گمشده هنگام
تجزیه پرچم با خروج `2` رد می‌شود. `--exit-code` معادل `--fail-on fail` است؛
اگر هر دو داده شوند `--fail-on` برنده است.

## خروجی JSON

همه JSON با تورفتگی دو فاصله و newline پایانی چاپ می‌شود.

| فرمان | شکل |
|-------|-----|
| `detect --json` | یک `SystemSnapshot`: `os`، `kernel`، `virtualization`، `systemd`، `package_manager`، `services`، `users`، `listening_ports`، `firewall`، `ssh`، `mac`، `filesystems`، `collected_at`. |
| `audit --json`، `verify --json` | یک `AuditReport`: `generated_at`، `system`، `profile`، `role`، `results[]`، `summary`، `coverage`، `categories[]`، `score`، `grade`. |
| `plan --json` | آرایه‌ای از `PlanItem`. |
| `history --json` | آرایه‌ای از `Transaction`. |
| `show --json` | یک `Transaction`. |
| `rules list --json` | آرایه‌ای از `Rule`. |
| `profile list --json` | شیئی کلیدگذاری‌شده با نام پروفایل. |

### فیلدهای نتیجه ممیزی

هر ورودی `results` یک `CheckResult` است:

| فیلد | نوع | توضیح |
|------|-----|-------|
| `rule_id` | string | شناسه پایدار کنترل، مثلاً `CNAAX-SSH-001`. |
| `category` | string | دسته قاعده، برگرفته از قاعده. |
| `status` | enum | `PASS`، `FAIL`، `WARN`، `NOT_APPLICABLE`، `UNSUPPORTED`، `ERROR` یا `SKIPPED`. |
| `severity` | enum | `CRITICAL`، `HIGH`، `MEDIUM`، `LOW` یا `INFO`. |
| `change_risk` | enum | ریسک اعمال اصلاح. |
| `lockout_risk` | enum | ریسک از دست دادن دسترسی مدیریتی. |
| `current` | string | مقدار مشاهده‌شده، وقتی هندلر بتواند گزارش دهد. |
| `expected` | string | مقدار یا شرط لازم. |
| `details` | string | زمینه خوانا از بررسی. |
| `error` | string | خطای بررسی، در صورت وجود. |
| `remediation_available` | bool | قاعده گام اصلاح تعریف کرده است. |
| `automatic_remediation` | bool | CNAAX می‌تواند آن اصلاح را با هندلر شناخته‌شده اجرا کند. |
| `confirmation_required` | bool | مورد برنامه‌ریزی‌شده بدون `--yes` پرسش خواهد کرد. |

`summary` شمارنده‌های هر وضعیت به‌همراه شمارنده‌های شدت برای یافته‌های
`FAIL`/`WARN` را دارد: `critical`، `high`، `medium`، `low`، `info`، `pass`،
`fail`، `warn`، `not_applicable`، `unsupported`، `error`، `skipped`.
`categories` همان شمارنده‌ها را بر اساس دسته قاعده، مرتب‌شده با نام، گروه‌بندی
می‌کند. `coverage` شامل `total`، `evaluated`، `percent` و شمارنده‌های هر
وضعیت (`pass`، `fail`، `warn`، `not_applicable`، `unsupported`، `error`،
`skipped`) است. `evaluated` فقط `PASS`، `FAIL` و `WARN` را می‌شمارد؛ `percent`
عدد صحیح `evaluated * 100 / total` است.

### وضعیت‌ها و شدت‌ها

| وضعیت | ارزیابی‌شده محسوب می‌شود | معنا |
|-------|---------------------------|------|
| `PASS` | بله | کنترل برآورده شده است. |
| `FAIL` | بله | کنترل نقض شده است. |
| `WARN` | بله | نقض جزئی یا شرطی؛ جریمه نصف می‌شود. |
| `NOT_APPLICABLE` | خیر | پلتفرم، نقش یا پیش‌نیاز کنترل را کنار گذاشته است. |
| `UNSUPPORTED` | خیر | قابلیت لازم در دسترس نیست یا مشاهده ممکن نیست. |
| `ERROR` | خیر | خود بررسی شکست خورده است. |
| `SKIPPED` | خیر | ارزیابی عامدانه انجام نشده است. |

شدت‌ها `INFO`، `LOW`، `MEDIUM`، `HIGH` و `CRITICAL` هستند و به همین ترتیب
رتبه دارند. شدت جریمه امتیاز `FAIL`/`WARN` و آستانه‌های شدتی `--fail-on` را
تعیین می‌کند. قابلیت ناموجود یا ناخوانا به‌صورت `UNSUPPORTED`/`NOT_APPLICABLE`
نمایان می‌ماند و هرگز به قبولی تبدیل نمی‌شود.

### فیلدهای تراکنش

یک `Transaction` شامل `id`، `started_at`، `completed_at`، `profile`، `role`،
`system_fingerprint`، `dry_run`، `safe`، `status`، `items[]`، `backups[]` و
`created_files[]` است. هر مورد شامل `rule_id`، `description`، `status`،
`actions[]`، `backups[]`، `created_files[]`، `verify_status` و `error` است.
هر پشتیبان مسیر اصلی، مسیر پشتیبان، حالت، UID، GID، SHA-256 و زمان ایجاد را
ثبت می‌کند.

## مدل امتیاز

امتیاز ممیزی یک نشانگر وضعیت روی کنترل‌های ارزیابی‌شده است، نه تضمین امنیت:

| شدت | جریمه `FAIL` | جریمه `WARN` |
|-----|--------------|--------------|
| `CRITICAL` | 25 | 12 |
| `HIGH` | 10 | 5 |
| `MEDIUM` | 5 | 2 |
| `LOW` | 2 | 1 |
| `INFO` | 0 | 0 |

`score = max(0, 100 - total penalty)`. وضعیت‌های `PASS`، `NOT_APPLICABLE`،
`UNSUPPORTED`، `ERROR` و `SKIPPED` سهمی ندارند. یک میزبان می‌تواند امتیاز 100
داشته باشد در حالی که کنترل‌ها `UNSUPPORTED` هستند؛ پس امتیاز را همراه خلاصه و
`coverage` بخوانید.

### صداقت رتبه و پوشش

`grade` از امتیاز و `coverage` با یک کمک‌تابع مشترک محاسبه می‌شود که خروجی
انسان، TUI و JSON همه از آن استفاده می‌کنند:

| امتیاز | پوشش کامل (`evaluated == total`) | پوشش جزئی/بدون ارزیابی |
|--------|----------------------------------|-------------------------|
| 90–100 | `EXCELLENT` | `GOOD (PARTIAL)` |
| 80–89 | `GOOD` | `GOOD (PARTIAL)` |
| 60–79 | `FAIR` | `FAIR (PARTIAL)` |
| 40–59 | `AT RISK` | `AT RISK (PARTIAL)` |
| 0–39 | `CRITICAL` | `CRITICAL (PARTIAL)` |

اگر هیچ قاعده‌ای انتخاب نشده باشد (`total == 0`) رتبه `NOT EVALUATED` است. اگر
قاعده انتخاب شده اما هیچ‌کدام ارزیابی نشده باشد (`evaluated == 0`) رتبه
`NO EVALUATED CONTROLS` است. گزارشی با نتایج `NOT_APPLICABLE`، `UNSUPPORTED`،
`ERROR` یا `SKIPPED` پوشش جزئی دارد و هرگز نمی‌تواند `EXCELLENT` نشان دهد.
نمای انسان `coverage N% (evaluated/total evaluated)` به‌همراه شمارنده‌های
وضعیت‌های ارزیابی‌نشده چاپ می‌کند.

### نمونه واقعی خروجی ممیزی

خروجی زیر واقعی و بدون رنگ CNAAX 1.3.5 روی یک میزبان Fedora با کاربر بدون
دسترسی ممتاز است. یافته‌ها به پیکربندی میزبان وابسته‌اند؛ این نمونه یک خط
پایه جهانی نیست. برای خروجی دقیق، همان دستور را روی میزبان خود اجرا کنید.
خروجی خوانای CLI عیناً به زبان انگلیسی است و بنر برای کوتاهی حذف شده است.

```text
$ NO_COLOR=1 cnaax audit --profile standard --role generic-server
  Linux security audit & hardening  ·  1.3.5
  ────────────────────────────────────────────────────────────────────────────

  ╭─ Security posture ───────────────────────────────────────────────────────╮
  │                                                                          │
  │     80 / 100   GOOD                                                      │
  │    ██████████████████████████████████████████████░░░░░░░░░░░░            │
  │    coverage 100% (11/11 evaluated)                                       │
  │                                                                          │
  │    profile standard   role generic-server                                │
  ╰──────────────────────────────────────────────────────────────────────────╯

  [PASS 8] [FAIL 3]

  ▌ Categories
  Filesystem        ██████████████████████████  2 pass
  Firewall          ██████████████████████████  1 pass
  Logging           ██████████████████████████  1 pass
  Network           ██████████████████████████  1 pass
  Services          ░░░░░░░░░░░░░░░░░░░░░░░░░░  1 fail
  SSH               ████████░░░░░░░░░░░░░░░░░░  2 fail  · 1 pass
  Sudo              ██████████████████████████  1 pass
  Users             ██████████████████████████  1 pass

  ▌ Findings  (3)

  ╭─ [FAIL] [MEDIUM] CNAAX-SVC-001 ──────────────────────────────────────────╮
  │ ● clamav-freshclam.service loaded failed failed ClamAV virus database u… │
  │ Current    failed units present                                          │
  │ Expected   no failed systemd units                                       │
  │                                                                          │
  │ change LOW   lockout LOW   remediation audit only                        │
  ╰──────────────────────────────────────────────────────────────────────────╯

  ╭─ [FAIL] [HIGH] CNAAX-SSH-001 ────────────────────────────────────────────╮
  │ no non-empty authorized_keys file found for administrative user chi3f    │
  │ Current    PermitRootLogin=prohibit-password                             │
  │ Expected   PermitRootLogin=no                                            │
  │                                                                          │
  │ change MEDIUM   lockout HIGH   remediation available                     │
  ╰──────────────────────────────────────────────────────────────────────────╯

  ╭─ [FAIL] [MEDIUM] CNAAX-SSH-004 ──────────────────────────────────────────╮
  │ Current    MaxAuthTries=6                                                │
  │ Expected   MaxAuthTries=4                                                │
  │                                                                          │
  │ change LOW   lockout LOW   remediation available                         │
  ╰──────────────────────────────────────────────────────────────────────────╯

  This score is an indicator of evaluated controls only.
  It is not proof that the system is secure.
```

## داشبورد تعاملی

`cnaax tui` یک نمای تمام‌صفحه و کلیدمحور روی همان فراخوانی‌های موتور باز
می‌کند. کاملاً فقط‌خواندنی است: هیچ کنش apply یا rollback، هیچ افزایش دسترسی و
هیچ تغییر وضعیت ندارد.

| کلید | کنش |
|------|-----|
| `Tab` / `Shift-Tab`، `←` / `→` | نمای بعدی / قبلی. |
| `a` `d` `p` `b` `t` | پرش به داشبورد، یافته‌ها، برنامه، قواعد، تاریخچه. |
| `↑` `↓`، `k` `j` | حرکت مکان‌نما. |
| `PgUp` / `PgDn` | حرکت یک صفحه. |
| `Home` / `End`، `g` / `G` | اولین / آخرین ردیف. |
| `Enter` یا `Space` | باز یا بسته کردن جزئیات ردیف انتخاب‌شده. |
| `f` | چرخه فیلتر یافته‌ها: ALL، FAIL، WARN، ERROR، N/A، UNSUPPORTED. |
| `r` | محاسبه دوباره cacheهای ممیزی، برنامه، قواعد و تاریخچه. |
| `?` | نمایش/پنهان کردن راهنما. |
| `q` دو بار، یا `Esc` دو بار | خروج؛ فشار اول آماده‌سازی خروج است. |
| `Ctrl-C` | خروج فوری. |

چیدمان با ترمینال تطبیق می‌یابد. زیر 46 × 10 سلول، TUI پیام تغییر اندازه نشان
می‌دهد نه قاب فشرده. styling از همان قواعد رنگ CLI پیروی می‌کند.

## کنترل رنگ

خروجی خوانا برای انسان فقط هنگام نوشتن روی ترمینال styling می‌شود. رنگ به‌طور
خودکار برای خروجی غیرتعاملی، `TERM=dumb` و هر یک از موارد زیر غیرفعال می‌شود:

- `NO_COLOR` با هر مقدار غیرخالی (استاندارد واقعی)؛
- `CNAAX_NO_COLOR` با مقدار truthy؛
- `CLICOLOR=0`.

رنگ را می‌توان با `CNAAX_COLOR` یا `CLICOLOR_FORCE` روی مقدار truthy
(`1`، `on`، `yes`، `true`) اجبار کرد. `--no-color` styling را برای یک فراخوانی
غیرفعال می‌کند. خروجی JSON مستقل از محیط هرگز رنگی نیست.

## تعیین پوشه

قواعد و پروفایل‌ها به این ترتیب حل می‌شوند:

1. پرچم‌های `--rules` / `--profiles`.
2. `CNAAX_RULES_DIR` / `CNAAX_PROFILES_DIR`.
3. `./rules` و `./profiles` در پوشه جاری، برای استفاده از مخزن.
4. داده نصب‌شده:
   - به‌عنوان root، همیشه `/usr/share/cnaax`؛
   - به‌عنوان غیرroot، ابتدا `$XDG_DATA_HOME/cnaax` پرشده (پیش‌فرض
     `~/.local/share/cnaax`)، سپس `/usr/share/cnaax` وقتی بسته بومی یا نصب
     root آن را فراهم کند، و در غیر این صورت مسیر کاربری.

وضعیت تراکنش همیشه جدا است: `/var/lib/cnaax` برای root و
`$XDG_STATE_HOME/cnaax` (پیش‌فرض `~/.local/state/cnaax`؛ مقدار خالی نادیده
گرفته می‌شود) در غیر این صورت. این دو تاریخچه عامدانه هرگز مخلوط نمی‌شوند و
حذف بسته بومی `/var/lib/cnaax` را برای بازگردانی حفظ می‌کند.

## دقت ممتاز

برخی بررسی‌ها برای مشاهده دقیق میزبان به root نیاز دارند: پیکربندی اصلی SSH،
پوشه‌های CNI، وضعیت فایروال و چند فایل سیستمی. بدون دسترسی، موتور به
پیش‌فرض‌های مستند sshd برمی‌گردد و محدودیت را در `details` گزارش می‌کند، نه
اینکه قبولی ادعا کند. وقتی نتیجه مبنای تصمیم است ممیزی را با `sudo` اجرا کنید.

## جستارهای وابسته

- [نصب و ساخت](Install-and-Build.md) — پوشه‌ها، ارتقا، حذف
- [قواعد و هندلرها](Rules-and-Handlers.md) — زبان قاعده
- [پروفایل‌ها](Profiles.md) — ارث‌بری و حل
- [نقش‌های سرور](Server-Roles.md) — محدودیت نقش
- [مدل ایمنی](Safety-Model.md) — مرز حالت ایمن
- [تراکنش‌ها و بازگردانی](Transactions-and-Rollback.md) — رکورد تراکنش و بازیابی
- [عیب‌یابی](Troubleshooting.md) — خطاهای رایج زمان اجرا
- [نقشه راه](Roadmap.md) — پوشش اولویت‌دار آینده
