<p align="center" dir="rtl">
  <a href="../index.html">
    <img src="../assets/cnaax-logo.png" alt="CNAAX — ممیزی و سخت‌سازی امنیت" width="420">
  </a>
</p>

<p align="center" dir="rtl">
  <strong>ویکی CNAAX</strong> ·
  <a href="../index.html">خانه</a> ·
  <a href="../Profiles.md" lang="en" dir="ltr">English</a>
</p>

---

# پروفایل‌ها

پروفایل‌ها مجموعه‌های نام‌دار قواعد هستند. آن‌ها داده خالص‌اند — بدون منطق موتور — و از ارث‌بری پشتیبانی می‌کنند. پروفایل‌ها در پوشه profiles زندگی می‌کنند؛ پروفایل‌های نقش سرور در زیرپوشه `server/` قرار دارند.

## حل پروفایل

انتخاب پروفایل `P` حل می‌کند:

1. هر جد در `inherits` (به‌صورت بازگشتی و ایمن در برابر چرخه)
2. سپس `rules` خود `P`

به همین ترتیب، بدون تکرار و با حفظ ترتیب. هر قاعده ارجاع‌شده باید وجود داشته باشد، وگرنه `audit`/`plan`/`apply` با خطای صریح شکست می‌خورند. نام پروفایل ناشناخته نیز صریحاً شکست می‌خورد — `plan --profile nonexistent` هرگز بی‌صدا چیز دیگری را ممیزی نمی‌کند. نام ویژه `all` (بدون حساسیت به حروف) همه قواعد بارگذاری‌شده را انتخاب می‌کند.

```sh
cnaax audit --profile standard
cnaax audit --profile all
cnaax plan --profile high-security --dry-run
```

## پروفایل‌های همراه

| پروفایل | ارث‌بری از | قواعد خودش |
|---------|-----------|------------|
| `basic` | — | USR-001، SUDO-001، FS-001، FS-002، SVC-001، LOG-001 |
| `standard` | basic | SSH-001، SSH-003، SSH-004، NET-001، FW-001 |
| `strict` | standard | SSH-002 |
| `high-security` | strict | — (هر چیزی که strict دارد) |
| `web` | standard | — |
| `database` | standard | — |
| `proxy` | standard | — |
| `bastion` | strict | — |
| `container-host` | basic | SSH-001، SSH-003، SSH-004، FW-001 |

مجموعه‌های مؤثر قواعد:

| پروفایل | قواعد | یادداشت |
|---------|-------|---------|
| `basic` | ۶ | کم‌ریسک‌ترین پایه. |
| `standard` | ۱۱ | سخت‌سازی SSH، ارسال بسته و شناسایی فایروال را اضافه می‌کند. |
| `strict` | ۱۲ | `PasswordAuthentication no` را اضافه می‌کند. |
| `high-security` | ۱۲ | همان مجموعه strict. |
| `web` | ۱۱ | مجموعه standard. |
| `database` | ۱۱ | مجموعه standard. |
| `proxy` | ۱۱ | مجموعه standard. |
| `bastion` | ۱۲ | مجموعه strict. |
| `container-host` | ۱۰ | basic به‌همراه چهار قاعده standard؛ استثناهای شبکه بر اساس نقش اعمال می‌شوند. |

یادداشت: `container-host` شامل CNAAX-SSH-001 است که فهرست نقش‌های مجازش `container-host` را ندارد — بنابراین زیر `--role container-host` آن قاعده صادقانه `NOT_APPLICABLE` گزارش می‌شود و نه بی‌صدا حذف.

## ساخت پروفایل

```yaml
# profiles/custom/my-server.yaml
name: my-server
description: >
  Baseline plus the controls our servers need.
inherits:
  - standard
rules:
  - CNAAX-SUDO-001
  # add more IDs
```

- نام‌ها باید در همه فایل‌های پروفایل یکتا باشند.
- با ارث‌بری چیزی حذف نمی‌شود: فرزند فقط قاعده اضافه می‌کند.
- چرخه‌های ارث‌بری شناسایی و رد می‌شوند.
- پروفایل می‌تواند در زیرپوشه باشد؛ بارگذاری بازگشتی است.

هر زمان اعتبارسنجی کنید:

```sh
./bin/cnaax profile validate
./bin/cnaax audit --profile my-server --role web-server
```

## پروفایل در برابر نقش

پروفایل‌ها انتخاب می‌کنند **کدام قواعد** بررسی شوند؛ نقش‌ها تعیین می‌کنند **آیا یک قاعده به این نوع سرور اعمال می‌شود**. این دو متعامدند و متقابلاً بررسی نمی‌شوند:

```sh
# معتبر: پروفایل قواعد را انتخاب می‌کند، نقش قابلیت اعمال را فیلتر می‌کند
cnaax audit --profile database --role bastion
```

بیشتر بخوانید در [نقش‌های سرور](Server-Roles.md).

## راهنمای عملیاتی

| هدف | با این شروع کنید |
|-----|------------------|
| نخستین استقرار با کمترین ریسک | `basic` |
| سرور تولیدی عمومی | `standard` |
| سرور مدیریت‌شده با کلید SSH | `strict` |
| محیط کنترل‌شده با اطمینان بالا | `high-security` |
| سرور نقش‌محور | پروفایل متناظر در `server/` |

> پروفایل‌ها نقطه شروع‌اند، نه گواهی انطباق. پیش از اعمال هر چیزی، مجموعه مؤثر قواعد را با `cnaax profile list` مرور کنید.

## جستارهای وابسته

- [فهرست قواعد](Rule-Catalog.md) — هر قاعده چه می‌کند
- [نقش‌های سرور](Server-Roles.md) — معنای نقش
- [مرجع خط فرمان](CLI-Reference.md) — رفتار `--profile`
