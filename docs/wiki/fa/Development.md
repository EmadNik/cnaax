<p align="center" dir="rtl">
  <a href="../index.html">
    <img src="../assets/cnaax-logo.png" alt="CNAAX — ممیزی و سخت‌سازی امنیت" width="420">
  </a>
</p>

<p align="center" dir="rtl">
  <strong>ویکی CNAAX</strong> ·
  <a href="../index.html">خانه</a> ·
  <a href="../Development.md" lang="en" dir="ltr">English</a>
</p>

---

# توسعه

## پیش‌نیازها

- Go نسخه ۱.۲۴ یا جدیدتر
- میزبان توسعه لینوکس (موتور لینوکس را هدف می‌گیرد؛ تست‌ها تا حد امکان از اجراگرهای جعلی استفاده می‌کنند)
- `make`
- `sh` سازگار با POSIX برای نصب‌کننده و اسکریپت‌های بررسی

تنها وابستگی Go بسته `gopkg.in/yaml.v3` است. پروژه آگاهانه از درخت وابستگی بزرگ پرهیز می‌کند؛ TUI و استایل ترمینال با کتابخانه استاندارد و ANSI/termios خام پیاده‌سازی شده‌اند.

## چیدمان مخزن

```text
cmd/cnaax/           نقطه ورود CLI و توزیع فرمان
internal/app/        هماهنگی، قفل، چاپ
internal/engine/     ارزیابی، برنامه‌ریزی، اعمال، تأیید، بازگردانی
internal/model/      انواع مشترک و شماره‌گذاری‌های استاندارد
internal/rules/      بارگذار قواعد YAML
internal/policy/     بارگذار پروفایل و ارث‌بری
internal/sysinfo/    شناسایی سیستم
internal/fsutil/     انتزاع فایل‌سیستم اتمیک
internal/run/        انتزاع اجرای فرمان
internal/ui/         تم و رندر CLI
internal/tui/        داشبورد تعاملی
internal/version/    رشته نسخه
rules/               قواعد YAML همراه
profiles/            پروفایل‌های YAML همراه
schemas/             شِماهای داده
scripts/             نصب، حذف، بررسی‌ها
docs/wiki/           این مستندات (انگلیسی + فارسی)
```

## ساخت و تست

```sh
make build     # bin/cnaax
make test      # go test ./...
make fmt       # gofmt -w .
make vet       # go vet ./...
make clean     # حذف bin/
```

بررسی‌های کامل:

```sh
sh scripts/test.sh        # بررسی قالب + vet + تست‌ها
sh scripts/dev-check.sh   # ساخت + vet + تست‌ها + اعتبارسنجی قواعد/پروفایل‌ها
```

اگر فایلی نیاز به قالب‌بندی داشته باشد `scripts/test.sh` با کد غیرصفر خارج می‌شود. پیش از commit درخت را `gofmt`-تمیز نگه دارید.

## افزودن قاعده

1. فایل `rules/<category>/CNAAX-<CAT>-<NNN>.yaml` بسازید.
2. شناسه یکتا و پایدار بدهید.
3. هندلر بررسی و پارامترها را تعریف کنید.
4. اصلاح را تنها اگر نتیجه قابل تأیید است تعریف کنید.
5. شدت، ریسک تغییر، ریسک قفل‌شدن، تأثیر و تأیید را پر کنید.
6. قاعده را به پروفایل‌های مناسب اضافه کنید.
7. اعتبارسنجی کنید:

```sh
make build
./bin/cnaax rules validate
./bin/cnaax profile validate
./bin/cnaax audit --profile all --json > /tmp/audit.json
```

8. آن را در [فهرست قواعد](Rule-Catalog.md) و اگر رفتار جدیدی معرفی می‌کند در [قواعد و هندلرها](Rules-and-Handlers.md) مستند کنید.

## افزودن پروفایل

```yaml
# profiles/custom/my-server.yaml
name: my-server
description: Baseline plus the controls our servers need.
inherits:
  - standard
rules:
  - CNAAX-SUDO-001
```

نام پروفایل‌ها سراسری و یکتا هستند؛ چرخه‌های ارث‌بری رد می‌شوند. با `./bin/cnaax profile validate` اعتبارسنجی کنید.

## قراردادهای کد

- سیاست را از CLI دور نگه دارید؛ هندلرها متعلق به موتورند.
- بدون درج پوسته. از انتزاع اجراگر با برش‌های آرگومان صریح استفاده کنید.
- تغییرات از نوشتن اتمیک `fsutil` عبور کنند.
- قبل از تغییر پشتیبان بگیرید؛ بعد تأیید کنید؛ در شکست بازگردانی کنید.
- خطاهای صریح با زمینه برگردانید؛ بی‌صدا رد نکنید.
- تست‌های جدول‌محور نزدیک بسته تحت تست اضافه کنید.
- وقتی رفتار، پرچم‌ها یا قالب داده تغییر می‌کند این ویکی را به‌روز کنید.

## قراردادهای مستندسازی

- صفحات انگلیسی در `docs/wiki/*.md`.
- صفحات فارسی در `docs/wiki/fa/*.md` و آینه ساختار انگلیسی.
- هر دو نسخه باید در همان تغییر به‌روز شوند.
- هاب بصری `docs/wiki/index.html` با `assets/wiki.css` و `assets/wiki.js` مشترک است.
- پیوندهای داخلی نسبی‌اند؛ آن‌ها را از هر دو درخت زبان کارا نگه دارید.
- از پالت `#080808` / `#FAF0DF` استفاده کنید؛ رنگ برند جدیدی اضافه نکنید.

## نسخه‌گذاری

`internal/version/version.go` تنها منبع حقیقت است؛ `VERSION` آن را بازتاب می‌دهد. هنگام انتشار هر دو و مستندات را به‌روز کنید.

## جستارهای وابسته

- [معماری](Architecture.md) — مسئولیت بسته‌ها
- [قواعد و هندلرها](Rules-and-Handlers.md) — جزئیات ساختار
- [پروفایل‌ها](Profiles.md) — قواعد ارث‌بری
- [نصب و ساخت](Install-and-Build.md) — درون نصب‌کننده
