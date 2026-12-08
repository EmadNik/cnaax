<p align="center" dir="rtl">
  <a href="../index.html">
    <img src="../assets/cnaax-logo.png" alt="CNAAX — ممیزی و سخت‌سازی امنیت" width="420">
  </a>
</p>

<p align="center" dir="rtl">
  <strong>ویکی CNAAX</strong> ·
  <a href="../index.html">خانه</a> ·
  <a href="../Rules-and-Handlers.md" lang="en" dir="ltr">English</a>
</p>

---

# قواعد و هندلرها

قواعد اسناد YAML هستند که به‌صورت بازگشتی از پوشه قواعد بارگذاری می‌شوند. شناسه قواعد، شناسه‌های پایدار و شبه‌API هستند و باید یکتا باشند. قواعد داده‌محور می‌مانند: افزودن یا ویرایش قاعده هرگز نیازمند تغییر کد Go نیست.

## ساختار قاعده

```yaml
id: CNAAX-SSH-001              # الزامی، تغییرناپذیر
name: Disable direct root SSH login
description: >
  ...
category: ssh                  # الزامی (برای گروه‌بندی)
severity: HIGH                 # الزامی: INFO LOW MEDIUM HIGH CRITICAL
change_risk: MEDIUM            # الزامی: LOW MEDIUM HIGH CRITICAL — خطر عملیاتی
risk_class: access-control     # گروه‌بندی آزاد

supported_platforms:           # در برابر ID / ID_LIKE فایل os-release
  - debian
  - ubuntu
  - fedora
  - rhel

requires:                      # پیش‌نیازهای حضور: openssh-server، systemd
  - openssh-server
conflicts: []
tags: []
profiles: []                   # اطلاعاتی؛ خود پروفایل‌ها قواعد را انتخاب می‌کنند

role_constraints:              # نگاه کنید به نقش‌های سرور
  allowed:  [generic-server, web-server, bastion]
  excluded: [container-host]

check:                         # الزامی
  handler: sshd.config
  params:
    key: PermitRootLogin
    expected: "no"

remediation:                   # اختیاری؛ حذف کنید تا فقط ممیزی بماند
  handler: sshd.config
  params:
    key: PermitRootLogin
    value: "no"

verify:                        # اعلانی؛ تأیید همیشه هندلر بررسی را دوباره اجرا می‌کند
  handler: sshd.config

rollback:                      # اعلانی؛ موتور پشتیبان‌هایی را که گرفته بازمی‌گرداند
  handler: ssh.restore_previous_config

impact:
  level: medium
  description: >
    ...

lockout_risk: MEDIUM           # LOW MEDIUM HIGH CRITICAL — احتمال از دست دادن دسترسی مدیریتی
requires_confirmation: true
```

### توضیح فیلدها

| فیلد | الزامی | هدف |
|------|--------|-----|
| `id` | بله | شناسه یکتای پایدار (قرارداد `CNAAX-<CAT>-<NNN>`). |
| `name` | بله | عنوان کوتاه انسانی. |
| `description` | توصیه‌شده | توضیح می‌دهد چرا کنترل مهم است و چه چیزی را مشاهده می‌کند. |
| `category` | بله | کلید گروه‌بندی برای گزارش‌ها و درخت قواعد. |
| `severity` | بله | شدت یافته: `INFO`، `LOW`، `MEDIUM`، `HIGH`، `CRITICAL`. |
| `change_risk` | بله | خطر عملیاتی اصلاح. |
| `lockout_risk` | خیر | احتمال از دست دادن دسترسی مدیریتی. |
| `supported_platforms` | خیر | فهرست مجاز `ID`/`ID_LIKE` فایل `os-release`. |
| `requires` | خیر | امکاناتی که باید وجود داشته باشند (`openssh-server`، `systemd`). |
| `role_constraints` | خیر | فهرست‌های مجاز/مستثنی نقش. |
| `check` | بله | هندلر بررسی و پارامترها. |
| `remediation` | خیر | هندلر اصلاح؛ برای قاعده فقط‌ممیزی حذف کنید. |
| `verify` / `rollback` | خیر | فراداده اعلانی؛ موتور همچنان با اجرای دوباره بررسی تأیید و از پشتیبان‌های خود بازگردانی می‌کند. |
| `impact` | توصیه‌شده | خلاصه پیامد انسانی. |
| `requires_confirmation` | خیر | تأیید تعاملی را اجباری می‌کند. |

## اعتبارسنجی هنگام بارگذاری

- `id`، `name`، `category` و `check.handler` باید وجود داشته باشند.
- `severity` و `change_risk` باید از مجموعه‌های مستند باشند.
- شناسه‌های تکراری قاعده رد می‌شوند.
- `check.handler` و `remediation.handler` غیرخالی باید از هندلرهای شناخته‌شده موتور باشند.
- ارجاع‌های پروفایل جداگانه با `profile validate` اعتبارسنجی می‌شوند.

قاعده ناسالم بارگذاری را شکست می‌دهد. CNAAX یک فایل قاعده را نیمه‌تفسیر نمی‌کند و بی‌صدا دور نمی‌اندازد.

## هندلرهای بررسی

| هندلر | پارامترهای الزامی | رفتار | نتیجه |
|-------|-------------------|-------|-------|
| `file.permission` | `path` | Stat فایل، مقایسه `mode` / `uid` / `gid` | FAIL در نبود فایل یا عدم تطابق |
| `sshd.config` | `key`، `expected` | مقایسه با پیکربندی مؤثر sshd (ابتدا drop-inها سپس فایل اصلی، مطابق sshd اولین تطابق برنده است)؛ کلیدهای تنظیم‌نشده به پیش‌فرض داخلی sshd برمی‌گردند | FAIL در عدم تطابق |
| `sysctl.value` | `key`، `expected` | خواندن `/proc/sys/<key path>` (جایگزین: `sysctl -n`)؛ مقایسه رشته دقیق | FAIL در عدم تطابق، UNSUPPORTED در نبود |
| `users.uid0` | — | تجزیه `/etc/passwd` | PASS تنها وقتی `root` تنها حساب UID صفر است |
| `service.active` | `name` | `systemctl is-active <name>` | خروج ۰ PASS، ۳ FAIL، غیر آن UNSUPPORTED |
| `firewall.backend` | — | از عکس وضعیت فایروال کشف‌شده استفاده می‌کند | PASS تنها وقتی وضعیت `active` است |
| `systemd.failed` | — | `systemctl list-units --state=failed` | PASS وقتی واحد شکست‌خورده‌ای نیست |

### جزئیات file.permission

پارامترها: `path`، `mode` (رشته اکتال، مثلاً `"0644"`)، `uid`، `gid` (همه اختیاری؛ هر زیرمجموعه‌ای قابل بررسی است)، و:

- `compare: equals` (پیش‌فرض) — مجوز باید دقیقاً مطابق باشد.
- `compare: restrictive` — فایل نباید مجوزی فراتر از `mode` بدهد؛ مجوزهای سخت‌گیرانه‌تر مطابق‌اند. مالکیت همچنان باید دقیقاً مطابق باشد.

این مقایسه وجود دارد تا فایلی که از قبل *سخت‌گیرانه‌تر* از انتظار است (مثلاً `/etc/shadow` با مجوز `0000`) قبول شود و نه رد، و تا اصلاح هرگز آن را باز نکند (نگاه کنید به [مدل ایمنی](Safety-Model.md)).

### جزئیات sshd.config

پیکربندی مؤثر با خواندن `/etc/ssh/sshd_config.d/*.conf` (ترتیب الفبایی) و سپس `sshd_config` اصلی ساخته می‌شود؛ **اولین رخداد برنده است**، مطابق معنای `Include` در ابتدای فایل. `compare` می‌تواند `equals` (پیش‌فرض)، `lte` یا `gte` باشد (مقایسه عددی برای کلیدهایی مانند `MaxAuthTries`).

### جزئیات sysctl.value

کلید به مسیر `/proc/sys` ترجمه می‌شود (`net.ipv4.ip_forward` ← `/proc/sys/net/ipv4/ip_forward`). مقادیر پس از حذف فاصله به‌صورت رشته دقیق مقایسه می‌شوند. اگر کلید وجود نداشته باشد، وضعیت `UNSUPPORTED` است.

## هندلرهای اصلاح

| هندلر | کنش تولیدشده | اثر |
|-------|--------------|-----|
| `file.permission` | `file_permission` | chmod به مجوز اعلام‌شده (برای قواعد محدودکننده فقط محدودسازی: `current & advertised`)، chown وقتی `uid`/`gid` داده شده باشد |
| `sshd.config` | `sshd_config` | به‌روزرسانی یا افزودن دستور در `/etc/ssh/sshd_config.d/00-cnaax.conf`، سپس اعتبارسنجی `sshd -t` و `systemctl reload ssh`/`sshd` |
| `sysctl.value` | `sysctl` | نوشتن `/etc/sysctl.d/99-cnaax-<key>.conf`، سپس `sysctl -p` (جایگزین `sysctl -w`) |

پارامترهای اصلاح می‌توانند مقدار را حذف کنند: `file.permission` به پارامترهای بررسی برمی‌گردد؛ `sshd.config`/`sysctl.value` به `key`/`expected` بررسی برمی‌گردند.

قواعدی که هندلر اصلاحشان خالی یا برای برنامه‌ریز ناشناخته است فقط‌ممیزی می‌مانند: برنامه آن‌ها را با `Remediation: NOT AVAILABLE` و یک هشدار فهرست می‌کند.

## فراداده ایمنی

- **`change_risk`** پاسخ می‌دهد «تغییر این مورد چقدر خطرناک است؟»
- **`lockout_risk`** پاسخ می‌دهد «آیا این کار می‌تواند دسترسی خودم را قطع کند؟»
- **`requires_confirmation`** حتی خارج از `--safe` یک `y` صریح اجباری می‌کند.
- **`impact`** پیامد را برای اپراتور توضیح می‌دهد.

حالت ایمن و منطق تأیید از این فراداده مصرف می‌کنند و آن را از هندلر بازمحاسبه نمی‌کنند.

## افزودن قاعده

1. فایل `rules/<category>/CNAAX-<CAT>-<NNN>.yaml` را با شناسه پایدار بسازید.
2. بررسی را تعریف کنید؛ اصلاح را **تنها اگر** نتیجه قابل تأیید است تعریف کنید (موتور پس از اعمال بررسی را دوباره اجرا می‌کند).
3. شدت، ریسک تغییر، ریسک قفل‌شدن و نیاز به تأیید را تعیین کنید.
4. قاعده را به پروفایل‌های مناسب اضافه کنید.
5. اعتبارسنجی کنید:

```sh
./bin/cnaax rules validate
./bin/cnaax profile validate
```

6. آن را روی میزبان نماینده ممیزی کنید و مقادیر مشاهده‌شده/انتظاری را در خروجی تأیید کنید.

## جستارهای وابسته

- [فهرست قواعد](Rule-Catalog.md) — ۱۲ قاعده همراه
- [پروفایل‌ها](Profiles.md) — انتخاب مجموعه قواعد
- [نقش‌های سرور](Server-Roles.md) — محدودیت‌های نقش
- [مدل ایمنی](Safety-Model.md) — نحوه اعمال فراداده ریسک
