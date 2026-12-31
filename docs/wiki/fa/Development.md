# توسعه

CNAAX یک پروژه Rust با سطح عامدانه کوچک است: یک crate، وابستگی‌های قفل‌شده،
بدون daemon، بدون code generation و با ساخت مستندات استاتیک. این صفحه مخزن،
گردش کار بررسی و قواعدی را که یک تغییر باید رعایت کند توصیف می‌کند.

## پیش‌نیازها

| ابزار | نسخه | کاربرد |
|-------|------|--------|
| Rust | stable | ساخت و تست موتور. |
| Cargo | همراه Rust | مدیریت وابستگی، ساخت، تست و clippy. |
| `rustfmt` | زنجیره سازگار | بررسی قالب‌بندی. |
| `clippy` | زنجیره سازگار | بررسی lint با هشدارها به‌عنوان خطا. |
| Make | هر نسخه سازگار با POSIX | اهداف راحتی. |
| `sh` سازگار با POSIX | هر نسخه | نصب‌کننده، حذف‌کننده، بسته‌بندی و اسکریپت‌های بررسی. |
| Python | 3.9+ | بازتولید مستندات HTML. |
| `python-markdown` | نسخه جاری | رندر منابع ویکی (`pip install markdown`). |
| `dpkg-deb` / `rpmbuild` | بسته‌های میزبان | ساخت مصنوعات انتشار `.deb`/`.rpm`. |
| Podman یا Docker | نسخه جاری | اجرای تست‌های یکپارچگی `scripts/test-packages.sh`. |

Linux پلتفرم هدف است. تست‌ها در جایی که رفتار مورد بررسی به میزبان واقعی نیاز
ندارد از فایل‌سیستم و اجراگر جعلی استفاده می‌کنند. crate Rust در `src/` تنها
پیاده‌سازی است.

## چیدمان مخزن

```text
src/main.rs          نقطه ورود CLI، تجزیه، توزیع
src/app.rs           هماهنگی، قفل، فیلتر ایمنی، رندر، قواعد کد خروج
src/engine.rs        ارزیابی، برنامه‌ریزی، اعمال، تأیید، بازگردانی
src/model.rs         انواع مشترک و شماره‌گذاری‌های استاندارد
src/rules.rs         بارگذار بازگشتی قواعد YAML
src/policy.rs        بارگذار پروفایل و حل ارث‌بری
src/sysinfo.rs       کشف سیستم
src/fsutil.rs        انتزاع فایل‌سیستم و نوشتن اتمیک
src/run.rs           انتزاع اجرای فرمان
src/ui/              تم ترمینال و خروجی خوانا
src/tui/             داشبورد تعاملی فقط‌خواندنی
src/version.rs       رشته نسخه
tests/               تست‌های یکپارچگی، fixture و اسکریپت
rules/               قواعد YAML عرضه‌شده، گروه‌بندی‌شده با دسته
profiles/            پروفایل‌های عرضه‌شده، شامل profiles/server
schemas/             اسکیمای JSON قواعد و پروفایل
scripts/             نصب، حذف، بررسی، smoke و بسته‌بندی انتشار
docs/wiki/           منابع Markdown، اسکریپت ساخت، assets
docs/release/        راهنمای نصب بسته‌ها و آرشیو انتشار
.github/workflows/   ماتریس CI لینوکس
```

## ساخت و تست

```sh
make build     # cargo build --locked --release -> bin/cnaax
make test      # cargo test --locked
make fmt       # cargo fmt
make vet       # cargo clippy --locked --all-targets -- -D warnings
make clean     # حذف bin/
```

بررسی‌های کامل:

```sh
sh scripts/test.sh        # cargo fmt --check + clippy قفل‌شده + تست‌های قفل‌شده
sh scripts/dev-check.sh   # ساخت قفل‌شده + clippy + تست‌ها + اعتبارسنجی قواعد/پروفایل
```

`scripts/test.sh` اگر فایلی نیاز به قالب‌بندی داشته باشد شکست می‌خورد؛ فقط
فهرست چاپ نمی‌کند. CI این بررسی‌ها را روی Ubuntu اجرا می‌کند، بسته‌های انتشار
را می‌سازد و بازتولیدپذیری آن‌ها را بررسی می‌کند، و ساخت و smoke یکپارچگی
فقط‌خواندنی را در کانتینرهای Debian، Ubuntu، Fedora و Rocky Linux (سازگار با
RHEL) نیز آزمون می‌کند. تست‌های fixture حضور/نبود SSH،
nftables/firewalld/بدون فایروال، طبقه‌بندی وضعیت فایروال و MAC، حالت‌های
umask، رفتار ممیزی غیرممتاز، ترتیب dry-run حالت ایمن و ماتریس کد خروج ممیزی
را پوشش می‌دهند. پیش از باز کردن pull request اسکریپت‌های بررسی محلی را اجرا
کنید.

## بسته‌بندی انتشار

مصنوعات انتشار به‌صورت بازتولیدپذیر برای Linux x86_64 از باینری استاتیک
`x86_64-unknown-linux-musl` ساخته می‌شوند:

```sh
scripts/package-release.sh
```

`SOURCE_DATE_EPOCH` زمان آرشیو و بسته را ثابت می‌کند؛ در غیر این صورت زمان
آخرین commit استفاده می‌شود. اسکریپت با `--locked --release` برای
`x86_64-unknown-linux-musl` می‌سازد، مسیر مخزن را remap می‌کند و در `dist/`
می‌نویسد:

- `cnaax-<version>-linux-x86_64.tar.gz` (به‌علاوه `.sha256`)
- `cnaax_<version>-1_amd64.deb` (به‌علاوه `.sha256`)
- `cnaax-<version>-1.x86_64.rpm` (به‌علاوه `.sha256`)
- `cnaax-<version>-linux-x86_64.PROVENANCE`
- `SHA256SUMS`

گزینه‌ها شامل `--output DIR`، `--formats tar,deb,rpm` (یا زیرمجموعه)،
`--skip-build`، `--binary PATH` و `--version VERSION` برای مهندسی انتشار و
تست‌ها است. `dpkg-deb` و `rpmbuild` از سوی میزبان فراهم می‌شوند. بسته Debian
mtime فایل‌ها را ثابت می‌کند، `Installed-Size` را به‌صورت قطعی از اندازه
فایل‌ها محاسبه می‌کند و `md5sums` می‌نویسد؛ spec فایل RPM `_buildhost` را
ثابت می‌کند، buildtime و clamp mtime مبتنی بر `SOURCE_DATE_EPOCH` را فعال
می‌کند، payload با xzdio انتخاب می‌کند، debuginfo/build-id post-processing را
غیرفعال می‌کند و `AutoReqProv: no` می‌گذارد. دو ساخت با
`SOURCE_DATE_EPOCH` یکسان مصنوعات بایت‌به‌بایت یکسان تولید می‌کنند.

آرشیو شامل باینری، درخت‌های قواعد و پروفایل‌ها، اسکریپت‌های نصب/حذف،
`LICENSE`، `README.md`، `INSTALL.md`، `VERSION` و `PROVENANCE` است. بسته‌های
`.deb` و `.rpm` باینری را در `/usr/bin/cnaax`، داده قواعد و پروفایل را زیر
`/usr/share/cnaax`، مستندات را زیر `/usr/share/doc/cnaax` و مجوز را زیر
`/usr/share/doc/cnaax/LICENSE` (Debian) یا
`/usr/share/licenses/cnaax/LICENSE` (RPM) نصب می‌کنند. فراداده بسته از
`LicenseRef-CSL-1.0-Draft` استفاده می‌کند و `LICENSE` را عیناً همراه دارد.

تست یکپارچگی انتشار باینری فعلی را بسته‌بندی می‌کند، فراداده، محتوا،
checksumها، `Installed-Size` قطعی، یکسانی مجوز و بازتولیدپذیری بایت‌به‌بایت را
اعتبارسنجی می‌کند، سپس آرشیو را استخراج می‌کند، در پیشوند موقت نصب می‌کند،
باینری نصب‌شده را اجرا می‌کند و پاک‌سازی uninstall/--purge را بررسی می‌کند.

اسکریپت `scripts/test-packages.sh [DIST_DIR]` نصب مصنوعات تولیدشده را در
کانتینرهای یک‌بارمصرف Debian 12، Ubuntu 22.04/24.04، Fedora 44 و Rocky Linux
9 با podman یا docker (بازنویسی با `CNAAX_CONTAINER_RUNTIME`) آزمایش می‌کند.
این اسکریپت یک جفت بسته نسخه جدیدتر مصنوعی از باینری آرشیو می‌سازد و فراداده و
مسیرهای مستندات، نسخه/ممیزی فقط‌خواندنی root و غیرroot، اعتبارسنجی
قواعد/پروفایل‌ها، نصب، ارتقا، تنزل/بازگردانی بسته، حذف/purge، نصب/حذف آرشیو و
بقای وضعیت تراکنش `/var/lib/cnaax` پس از حذف بسته را بررسی می‌کند.

این مصنوعات بدون Rust یا Cargo نصب می‌شوند. برای راهنمای چرخه عمر بسته و
آرشیو به [نصب و ساخت](Install-and-Build.md) نگاه کنید.

## ساخت مستندات

سایت HTML از Markdown تولید می‌شود. HTML تولیدشده را دستی ویرایش نکنید.

```sh
pip install markdown
python3 docs/wiki/build.py
```

ساخت:

1. هر صفحه فهرست‌شده در `PAGES` را از `docs/wiki/*.md` و
   `docs/wiki/fa/*.md` می‌خواند؛
2. Markdown را با جدول، code fence، admonition و فهرست مطالب رندر می‌کند؛
3. لینک‌های بین صفحه‌ها و درخت‌های زبانی را بازنویسی می‌کند؛
4. نتیجه را در shell مشترک از `docs/wiki/build.py` می‌پیچد؛
5. یک فایل HTML برای هر صفحه به‌علاوه `docs/wiki/index.html` و
   `docs/wiki/fa/index.html` می‌نویسد؛
6. `docs/wiki/assets/search-index.js` را دوباره تولید می‌کند.

منابع تنها artifactهای قابل ویرایش مستندات‌اند. اگر صفحه‌ای اضافه یا تغییر نام
داده می‌شود، `PAGES` و `GROUPS` در `docs/wiki/build.py` را به‌روزرسانی کنید تا
ناوبری، جست‌وجو، لینک‌های زبانی و pagerها سازگار بمانند. صفحه‌های انگلیسی و
فارسی باید ساختار و رفتار جاری متناظر داشته باشند.

ساخت وقتی فایل منبع گمشده باشد شکست می‌خورد. لینک‌های خروجی را بررسی نمی‌کند،
پس پس از تغییرات ساختاری یک link check اجرا کنید:

```sh
python3 docs/wiki/build.py
python3 - <<'PY'
from pathlib import Path
import re
root = Path("docs/wiki")
for page in list(root.glob("*.html")) + list(root.glob("fa/*.html")):
    html = page.read_text(encoding="utf-8")
    for href in re.findall(r'href="([^"#]+)', html):
        if href.startswith(("http", "mailto:", "//")):
            continue
        target = (page.parent / href.split("?")[0]).resolve()
        if not target.exists():
            print(f"{page}: missing {href}")
PY
```

## افزودن قاعده

1. `rules/<category>/CNAAX-<CAT>-<NNN>.yaml` بسازید.
2. از شناسه یکتا و پایدار استفاده کنید.
3. یک هندلر بررسی موجود انتخاب کنید؛ هندلر جدید نیازمند کد موتور و تست است،
   نه YAML.
4. اصلاح را فقط وقتی اضافه کنید که بررسی بتواند نتیجه را تأیید کند.
5. شدت، ریسک تغییر، ریسک قفل، تأثیر و تأیید را صادقانه تنظیم کنید.
6. شناسه را به پروفایل‌های مربوط اضافه کنید.
7. اعتبارسنجی:

```sh
make build
./bin/cnaax rules validate
./bin/cnaax profile validate
./bin/cnaax audit --profile all --role generic-server --json > /tmp/audit.json
./bin/cnaax plan --profile all --role generic-server --dry-run
```

8. کنترل را در [کاتالوگ قواعد](Rule-Catalog.md) و هر رفتار جدید را در
   [قواعد و هندلرها](Rules-and-Handlers.md) مستند کنید.

قاعده‌ای که نمی‌تواند موفقیت خود را مشاهده کند باید فقط‌ممیزی بماند. برای
اولویت پوشش جدید از [نقشه راه](Roadmap.md) استفاده کنید؛ کنترل‌های جدید را
بدون fixture و تأیید به پروفایل‌های عرضه‌شده عجله‌ای اضافه نکنید.

## افزودن پروفایل

```yaml
# profiles/server/app-server.yaml
name: app-server
description: Application servers with standard SSH hardening.
inherits:
  - standard
rules: []
```

نام پروفایل‌ها در کل درخت یکتاست. چرخه ارث‌بری و ارجاع قاعده ناشناخته رد
می‌شوند. با `./bin/cnaax profile validate` اعتبارسنجی کنید.

## افزودن هندلر

هندلرها در موتور کامپایل می‌شوند. برای افزودن:

1. نام را به dispatch هندلر بررسی یا اصلاح در `src/engine.rs` اضافه کنید.
2. مشاهده یا کنش را با انتزاع فایل‌سیستم و اجراگر پیاده‌سازی کنید، هرگز با درج
   پوسته.
3. تست‌های جدول‌محور برای قبولی، شکست، پشتیبانی‌نشده، خطا و موارد مرزی اضافه
   کنید.
4. پارامترها و معنای آن را در [قواعد و هندلرها](Rules-and-Handlers.md)
   مستند کنید.
5. تصمیم بگیرید تأیید چگونه رفتار کند. اگر هندلر قابل تأیید نیست، آن را
   به‌عنوان اصلاح ارائه نکنید.

## قواعد کد

- **سیاست در موتور می‌ماند.** CLI تجزیه و چاپ می‌کند؛ تصمیم نمی‌گیرد که تغییری
  ایمن است.
- **بدون درج پوسته.** برنامه‌ها را با برش آرگومان صریح از طریق `src/run.rs`
  فراخوانی کنید.
- **تغییرات اتمیک.** نوشتن‌ها از `fsutil::atomic_write` با اعمال صریح حالت
  عبور می‌کنند.
- **پشتیبان، اعمال، تأیید، بازگردانی.** هنگام افزودن نوع کنش این invariant را
  حفظ کنید.
- **شکست صریح.** خطاها را با زمینه مسیر، قاعده یا پروفایل برگردانید؛ داده
  بدشکل را بی‌صدا رد نکنید.
- **گزارش صادقانه.** پوشش و رتبه نباید نتایج جزئی را بزرگ‌نمایی کنند؛ رندرهای
  انسان، JSON و TUI را روی کمک‌تابع‌های مشترک نگه دارید.
- **سطح وابستگی را کوچک نگه دارید.** crate جدید به توجیه روشن نیاز دارد.
- **تست رفتار را پوشش دهد.** تست‌های fixture/جدول‌محور را به تست وابسته به محیط
  ترجیح دهید.
- **بدون ثبت secret.** تشخیص‌ها نباید محتوای فایلی را چاپ کنند که ممکن است
  اعتبارنامه داشته باشد.

## نسخه‌گذاری

`Cargo.toml` و `Cargo.lock` نسخه crate را نگه می‌دارند؛ `src/version.rs` و
`VERSION` رشته انتشار انسانی را فراهم می‌کنند. خروجی انتشار، نصب‌کننده و
مستندات باید هم‌خوان باشند. همه را با هم به‌روزرسانی کنید و اشاره‌های نسخه در
`docs/wiki/build.py` را هنگام تغییر نسخه نمایش‌داده‌شده اصلاح کنید.

## چک‌لیست commit

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
sh scripts/dev-check.sh
python3 docs/wiki/build.py
git diff --check
git status --short
```

درخت کار نباید `__pycache__` تولیدشده، باینری محلی یا فایل نشست نامرتبط داشته
باشد. تغییرات مستندات باید هر دو درخت زبانی را به‌روزرسانی کنند، حتی وقتی متن
فارسی ترجمه وفادار همان ساختار است.

## جستارهای وابسته

- [معماری](Architecture.md) — مسئولیت ماژول‌ها
- [قواعد و هندلرها](Rules-and-Handlers.md) — قرارداد هندلرها
- [پروفایل‌ها](Profiles.md) — قواعد ارث‌بری
- [نصب و ساخت](Install-and-Build.md) — نصب‌کننده، بسته‌ها و آرشیو انتشار
- [نقشه راه](Roadmap.md) — فرصت‌های اولویت‌دار پوشش
- [واژه‌نامه](Glossary.md) — اصطلاحات
