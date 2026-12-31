# نصب و ساخت

> **نخستین انتشار پایدار.** CNAAX 1.3.5 نخستین انتشار پایدار موتور Rust-native
> است. برای دیدن برجسته‌ها و checksumهای تأییدشده مصنوعات،
> [یادداشت‌های انتشار](https://github.com/EmadNik/cnaax/blob/main/docs/release/RELEASE_NOTES.md)
> را ببینید.

CNAAX به‌صورت یک باینری Rust همراه با دو درخت داده عرضه می‌شود: قواعد و
پروفایل‌ها. نه daemon دارد، نه پایگاه داده و نه وابستگی به مدیر بسته در زمان
اجرا. بنابراین نصب برابر است با کپی باینری به‌همراه داده YAML اعتبارسنجی‌شده.

## پیش‌نیازها

| پیش‌نیاز | جزئیات |
|---------|--------|
| Rust | زنجیره stable همراه Cargo برای ساخت از منبع. بسته‌بندی انتشار همچنین به هدف `x86_64-unknown-linux-musl` نیاز دارد. برای بسته‌ها یا آرشیوهای آماده لازم نیست. |
| `rustfmt` / `clippy` | فقط برای بررسی‌های توسعه؛ برای ساخت یا اجرا لازم نیست. |
| Linux | توزیع‌های مدرن مبتنی بر systemd. قواعد عرضه‌شده Debian، Ubuntu، Fedora و سیستم‌های سازگار با RHEL را هدف می‌گیرند. |
| پوسته | `sh` سازگار با POSIX برای نصب‌کننده، حذف‌کننده، بسته‌بندی و اسکریپت‌های تست. |
| Coreutils | `cp`، `mv`، `mkdir`، `find`، `chmod`، `sha256sum`، `tar` و ابزارهای استاندارد برای نصب‌کننده و بسته‌بندی. |
| ابزارهای بسته‌بندی | `dpkg-deb`، `rpmbuild`، `tar` و `gzip` فقط هنگام ساخت بسته‌های انتشار. |
| Container runtime | Podman یا Docker فقط برای `scripts/test-packages.sh`. |
| Make | اختیاری؛ Makefile یک پوشش راحتی حول Cargo و اسکریپت‌ها است. |

crate Rust از crateهای ثالث قفل‌شده ثبت‌شده در `Cargo.toml` و `Cargo.lock`
استفاده می‌کند (از جمله `serde`، `serde_json`، `serde_yaml`، `chrono`، `rand`،
`sha2` و `libc`). TUI و styling ترمینال از مدیریت ANSI/termios بدون چارچوب
خارجی TUI استفاده می‌کنند.

## ساخت از منبع

```sh
git clone https://github.com/EmadNik/cnaax.git
cd cnaax
make build
```

`make build` دستور `cargo build --locked --release` را اجرا و باینری را در
`bin/cnaax` کپی می‌کند. ابتدا `bin/` را می‌سازد، پس پس از `make clean` هم کار
می‌کند.

اهداف توسعه:

```sh
make build      # cargo build --locked --release -> bin/cnaax
make test       # cargo test --locked
make fmt        # cargo fmt
make vet        # cargo clippy --locked --all-targets -- -D warnings
make clean      # حذف bin/
sh scripts/test.sh        # بررسی قالب + clippy قفل‌شده + تست‌های قفل‌شده
sh scripts/dev-check.sh   # ساخت قفل‌شده + clippy + تست‌ها + اعتبارسنجی قواعد/پروفایل‌ها
```

`scripts/test.sh` وقتی فایلی نیاز به قالب‌بندی داشته باشد با کد غیرصفر خارج
می‌شود؛ فقط فهرست چاپ نمی‌کند. `scripts/dev-check.sh` علاوه بر آن داده قواعد و
پروفایل‌های عرضه‌شده را اعتبارسنجی می‌کند.

## نصب از بسته‌های آماده

`scripts/package-release.sh` مصنوعات بازتولیدپذیر Linux x86_64 را از یک باینری
استاتیک `x86_64-unknown-linux-musl` می‌سازد:

- `cnaax-1.3.5-linux-x86_64.tar.gz` — آرشیو قابل‌حمل شامل `bin/cnaax`،
  `rules/`، `profiles/`، `scripts/install.sh`، `scripts/uninstall.sh`،
  `LICENSE`، `README.md`، `INSTALL.md`، `VERSION` و `PROVENANCE`؛
- `cnaax_1.3.5-1_amd64.deb` — بسته بومی برای Debian و Ubuntu؛
- `cnaax-1.3.5-1.x86_64.rpm` — بسته بومی برای Fedora و سیستم‌های سازگار با
  RHEL؛
- `cnaax-1.3.5-linux-x86_64.PROVENANCE`، فایل‌های `.sha256` هر مصنوع و
  `SHA256SUMS`.

`PROVENANCE` commit، هدف، تاریخ ساخت (`SOURCE_DATE_EPOCH`)، نسخه کامپایلرها و
هش درخت باینری/داده را ثبت می‌کند. `SOURCE_DATE_EPOCH` زمان آرشیو و بسته را
ثابت می‌کند؛ در غیر این صورت زمان آخرین commit استفاده می‌شود. پیش از نصب همه
مصنوعات را بررسی کنید:

```sh
(cd dist && sha256sum -c SHA256SUMS)
```

باینری استاتیک هیچ وابستگی به نسخه glibc میزبان ندارد، بنابراین همان بسته روی
Debian، Ubuntu، Fedora و انتشارهای سازگار با RHEL اجرا می‌شود.

### بسته‌های بومی `.deb` و `.rpm`

```sh
sudo apt install ./dist/cnaax_1.3.5-1_amd64.deb    # Debian/Ubuntu
sudo dnf install ./dist/cnaax-1.3.5-1.x86_64.rpm   # Fedora/Rocky/RHEL
```

چیدمان بسته:

| مسیر | محتوا |
|------|-------|
| `/usr/bin/cnaax` | باینری استاتیک انتشار. |
| `/usr/share/cnaax/rules` | قواعد YAML عرضه‌شده. |
| `/usr/share/cnaax/profiles` | پروفایل‌های YAML عرضه‌شده. |
| `/usr/share/doc/cnaax/` | `README.md`، `INSTALL.md`، `PROVENANCE`؛ Debian همچنین `LICENSE` و `copyright` را نصب می‌کند. |
| `/usr/share/licenses/cnaax/LICENSE` | متن مجوز در بسته RPM. |

هر دو بسته `LicenseRef-CSL-1.0-Draft` را در فراداده ثبت می‌کنند و `LICENSE` را
عیناً همراه دارند. آن‌ها فقط مسیرهای بالا را مالک‌اند: وضعیت تراکنش
`/var/lib/cnaax` بخشی از بسته نیست، بنابراین حذف یا ارتقای CNAAX هرگز تاریخچه
تراکنش یا پشتیبان‌ها را دور نمی‌ریزد.

ارتقا و بازگردانی بسته، باینری و درخت‌های داده عرضه‌شده را جایگزین می‌کند:

```sh
sudo apt install ./cnaax_1.3.6-1_amd64.deb            # ارتقا (Debian/Ubuntu)
sudo apt install ./cnaax_1.3.5-1_amd64.deb            # بازگردانی نسخه بسته
sudo dnf upgrade ./cnaax-1.3.6-1.x86_64.rpm           # ارتقا (Fedora/RHEL)
sudo rpm -Uvh --oldpackage ./cnaax-1.3.5-1.x86_64.rpm # بازگردانی نسخه بسته
```

بازگردانی بسته یا باینری تغییرات پیکربندی میزبان را undo نمی‌کند. برای آن از
`cnaax rollback <transaction-id>` روی وضعیت حفظ‌شده استفاده کنید. پس از ارتقا
اعتبارسنجی کنید:

```sh
cnaax version
cnaax rules validate
cnaax profile validate
cnaax audit --profile standard --role generic-server
```

کاربران غیرroot به دسترسی نوشتن روی `/usr/share/cnaax` نیاز ندارند: حل داده
فرمان به درخت بسته‌بندی‌شده `/usr/share/cnaax` برمی‌گردد، در حالی که وضعیت
تراکنش همچنان کاربری زیر `$XDG_STATE_HOME/cnaax` (پیش‌فرض
`~/.local/state/cnaax`) می‌ماند.

حذف بسته بومی:

```sh
sudo apt remove cnaax      # یا: sudo apt purge cnaax
sudo dnf remove cnaax
```

حذف، باینری، قواعد، پروفایل‌ها و مستندات متعلق به بسته را پاک می‌کند.
`/var/lib/cnaax` برای بازگردانی باقی می‌ماند؛ فقط وقتی تاریخچه تراکنش دیگر
لازم نیست آن را دستی حذف کنید.

### آرشیو قابل‌حمل انتشار

آرشیو tar وقتی مدیر بسته در دسترس نیست یا برای نصب کاربری مفید است. شامل
`bin/cnaax`، `rules/`، `profiles/`، `scripts/install.sh`،
`scripts/uninstall.sh`، `LICENSE`، `README.md`، `INSTALL.md`، `VERSION` و
`PROVENANCE` است.

```sh
tar -xzf cnaax-1.3.5-linux-x86_64.tar.gz
cd cnaax-1.3.5-linux-x86_64
sudo ./scripts/install.sh          # یا ./scripts/install.sh برای نصب کاربری
```

نصب‌کننده آرشیو چیدمان انتشار را تشخیص می‌دهد، باینری همراه را بدون نیاز به
Rust یا Cargo استفاده می‌کند، داده و اسکریپت‌ها را نصب می‌کند،
قواعد/پروفایل‌ها را اعتبارسنجی می‌کند و `detect` را به‌عنوان smoke test اجرا
می‌کند.

## نصب از منبع

نصب‌کننده دو حالت آگاه از سطح دسترسی دارد و مقصدهای صریح را می‌پذیرد.

```sh
sudo make install              # نصب سراسری
make install                   # نصب برای کاربر جاری
sudo make uninstall            # حذف، با حفظ وضعیت تراکنش‌ها
sudo make uninstall-purge      # حذف وضعیت هم (نیازمند تأیید)
```

همان عملیات را می‌توان مستقیماً با اسکریپت‌ها اجرا کرد:

```sh
sudo ./scripts/install.sh
./scripts/install.sh
sudo ./scripts/uninstall.sh --purge --yes
./scripts/install.sh --help
./scripts/uninstall.sh --help
```

### مقصدها

| حالت | باینری | قواعد و پروفایل‌ها | وضعیت |
|------|--------|---------------------|-------|
| root (پیش‌فرض) | `/usr/local/bin/cnaax` | `/usr/share/cnaax` | `/var/lib/cnaax` |
| کاربر (پیش‌فرض) | `~/.local/bin/cnaax` | `~/.local/share/cnaax` | `~/.local/state/cnaax` |
| `--prefix P` صریح | `P/bin` | `P/share/cnaax` | بدون تغییر، مگر `--state-dir` داده شود |

`XDG_DATA_HOME` و `XDG_STATE_HOME` برای پیش‌فرض‌های کاربر رعایت می‌شوند.
کنترل دقیق‌تر:

```sh
./scripts/install.sh --bin-dir /opt/cnaax/bin --data-dir /opt/cnaax/data
./scripts/install.sh --state-dir /srv/cnaax/state
```

از طریق `make`، متغیرهای `PREFIX`، `BIN_DIR`، `DATA_DIR` و `STATE_DIR` به
گزینه‌های هم‌نام نصب‌کننده نگاشت می‌شوند. `ARGS` عیناً افزوده می‌شود:

```sh
make install PREFIX=/opt/cnaax ARGS=--no-build
make uninstall STATE_DIR=/opt/cnaax/state ARGS=--yes
```

متغیرهای خالی پیش‌فرض‌های آگاه از سطح دسترسی را نگه می‌دارند.

### نصب‌کننده چه می‌کند

1. checkout منبع یا بسته انتشار را تشخیص می‌دهد. در checkout منبع Cargo را
   بررسی و با `cargo build --locked --release` می‌سازد، مگر `--no-build` داده
   شود. در بسته انتشار از `bin/cnaax` همراه استفاده می‌کند.
2. در checkout منبع با `--no-build` از `./bin/cnaax` استفاده می‌کند.
3. باینری را اتمیک نصب می‌کند: کپی به `.cnaax.tmp.$$` در مقصد، تنظیم حالت
   `0755`، سپس rename روی هدف.
4. درخت قواعد و پروفایل‌ها را در پوشه داده کپی می‌کند.
5. پوشه وضعیت را می‌سازد و برای نصب ممتاز آن را به حالت `0700` محدود می‌کند.
6. هر فایل داده نصب‌شده را در `$DATA_DIR/.manifest` ثبت می‌کند تا نصب‌ها و
   حذف‌های بعدی دقیقاً روی همان چیزی عمل کنند که CNAAX تحویل داده است.
7. `$STATE_DIR/install-manifest` را با باینری، داده، وضعیت، نسخه و زمان
   می‌نویسد تا حذف‌کننده مجبور به حدس نباشد.
8. نتیجه را تأیید می‌کند: باینری نصب‌شده اجرا می‌شود، `rules validate` قبول
   می‌شود، `profile validate` قبول می‌شود و `detect` به‌عنوان smoke test اجرا
   می‌شود.

> **پوشه داده بیگانه رد می‌شود.** اگر پوشه داده هدف از قبل وجود دارد، manifest
> CNAAX ندارد و فایل‌های غیرYAML دارد، نصب‌کننده پیش از ایجاد هر چیزی متوقف
> می‌شود. یک `--data-dir` اختصاصی انتخاب کنید یا پوشه را پاک کنید.

### ارتقا و بازگردانی

اجرای دوباره نصب‌کننده مسیر ارتقا است. از بسته انتشار، آرشیو جدید را استخراج
و `scripts/install.sh` آن را با همان مقصدها اجرا کنید. manifest داده قبلی برای
تطبیق پوشه استفاده می‌شود: فایل‌هایی که نصب قبلی ثبت کرده اما دیگر عرضه
نمی‌شوند حذف می‌شوند و manifest جدید جای قدیمی را می‌گیرد. وضعیت، تاریخچه
تراکنش‌ها و پشتیبان‌ها حفظ می‌شوند. پس از ارتقا باینری و قواعد نصب‌شده را
اعتبارسنجی کنید:

```sh
cnaax version
cnaax profile validate
cnaax audit --profile standard --role generic-server
```

هیچ daemon خودبه‌روزرسان یا به‌روزرسان شبکه‌ای وجود ندارد. برای بازگردانی
باینری به انتشار قبلی، همان آرشیو قدیمی را با مقصدهای یکسان دوباره نصب کنید
(یا باینری قدیمی را نگه دارید و اتمیک جایگزین کنید). بسته‌های بومی `.deb` و
`.rpm` نیز برای 1.3.5 تولید می‌شوند؛ از مدیر بسته یا
`sudo rpm -Uvh --oldpackage` طبق توضیح بالا استفاده کنید. نصب باینری قدیمی‌تر
تغییرات پیکربندی میزبان را undo نمی‌کند؛ برای آن از
`cnaax rollback <transaction-id>` روی وضعیت حفظ‌شده استفاده کنید.

## حذف

### بسته‌های بومی

`apt remove`/`apt purge` یا `dnf remove`/`rpm -e` باینری، داده و مستندات متعلق
به بسته را حذف می‌کنند. آن‌ها وضعیت تراکنش `/var/lib/cnaax` را حذف نمی‌کنند،
پس تغییرات اعمال‌شده همچنان قابل بازیابی می‌مانند. آن وضعیت را فقط وقتی دیگر
لازم نیست دستی حذف کنید.

### نصب‌های آرشیو و منبع

حذف‌کننده manifest نصب را می‌خواند و این موارد را حذف می‌کند:

- باینری و هر فایل staging کهنه `.cnaax.tmp.*`؛
- دقیقاً همان فایل‌های قواعد و پروفایل ثبت‌شده در manifest داده؛
- پوشه‌هایی که خالی شده‌اند، هرگز ریشه‌های مشترک XDG و هرگز پوشه‌ای که هنوز
  فایل‌های ساخته‌نشده توسط CNAAX دارد.

وضعیت تراکنش‌ها به‌طور پیش‌فرض حفظ می‌شود تا تغییرات اعمال‌شده همچنان قابل
بازگردانی باشند. `--purge` پس از تأیید تعاملی آن را حذف می‌کند؛ برای
خودکارسازی با `--yes` ترکیب کنید. اجرای مکرر idempotent است.

حذف‌کننده از کار روی ریشه فایل‌سیستم و مسیرهای سیستمی محافظت‌شده خودداری
می‌کند. تجزیه manifest نسبت به فاصله ایمن است، پس پیشوندها و پوشه‌های وضعیت
حاوی فاصله کار می‌کنند.

### عیب‌یابی نصب

| نشانه | علت | راه‌حل |
|-------|-----|--------|
| `--no-build requires ./bin/cnaax` | artifact در checkout منبع وجود ندارد. | `make build` اجرا کنید یا `--no-build` را حذف کنید. |
| Cargo پیدا نشد | ساخت از منبع بدون زنجیره Rust. | Rust/Cargo را نصب کنید یا از بسته انتشار آماده استفاده کنید. |
| `already contains N non-CNAAX file(s)` | پوشه داده فایل بیگانه دارد و manifest ندارد. | از `--data-dir` اختصاصی استفاده کنید یا پوشه را پاک کنید. |
| `cannot create ... (try running with sudo)` | مقصد نیازمند دسترسی است. | با `sudo` اجرا کنید یا پیشوند قابل نوشتن انتخاب کنید. |
| راهنمای PATH پس از نصب کاربری | `~/.local/bin` در `PATH` نیست. | خط `export PATH=...` چاپ‌شده را به profile پوسته اضافه کنید. |
| `cannot write install manifest` | پوشه وضعیت قابل نوشتن نیست. | مجوزها را اصلاح کنید یا `--state-dir` بدهید. |
| حذف‌کننده نصب را پیدا نمی‌کند | وضعیت زیر مسیر دیگری نصب شده است. | `--bin-dir`، `--data-dir` و `--state-dir` را صریح بدهید. |
| وضعیت پس از حذف باقی می‌ماند | عامدانه برای بازگردانی حفظ می‌شود. | وقتی تاریخچه لازم نیست از `--purge` استفاده کنید. |

## تعیین پوشه در زمان اجرا

فرمان‌هایی که داده بارگذاری می‌کنند پوشه‌ها را به این ترتیب حل می‌کنند:

1. پرچم‌های `--rules` و `--profiles`؛
2. متغیرهای محیطی `CNAAX_RULES_DIR` و `CNAAX_PROFILES_DIR`؛
3. `./rules` و `./profiles` در پوشه جاری، برای checkout مخزن؛
4. مکان‌های نصب:
   - root همیشه از `/usr/share/cnaax` استفاده می‌کند؛
   - غیرroot ابتدا `$XDG_DATA_HOME/cnaax` پرشده (پیش‌فرض
     `~/.local/share/cnaax`) را ترجیح می‌دهد، سپس اگر بسته سیستمی یا نصب root
     آن را فراهم کند از `/usr/share/cnaax` استفاده می‌کند و در غیر این صورت
     به مسیر کاربری برمی‌گردد.

این کار به کاربران غیرroot اجازه می‌دهد داده بسته بومی را بدون دسترسی
خواندن/نوشتن به `/usr/share/cnaax` اجرا کنند، در حالی که نصب کاربری عامدانه
همچنان اولویت دارد. اجرای باینری از آرشیو بازشده یا checkout منبع ابتدا از
`--rules`/`--profiles`، `CNAAX_RULES_DIR`/`CNAAX_PROFILES_DIR` یا پوشه‌های
`rules`/`profiles` پوشه جاری استفاده می‌کند.

وضعیت تراکنش همیشه جدا حل می‌شود: `/var/lib/cnaax` برای root و
`$XDG_STATE_HOME/cnaax` (پیش‌فرض `~/.local/state/cnaax`) در غیر این صورت؛
مقدار خالی `XDG_STATE_HOME` نادیده گرفته می‌شود. تاریخچه root و کاربر عامدانه
جدا می‌مانند. حذف بسته بومی `/var/lib/cnaax` را برای بازگردانی حفظ می‌کند.

| متغیر | اثر |
|-------|-----|
| `CNAAX_RULES_DIR` | پوشه قواعد را بازنویسی می‌کند. |
| `CNAAX_PROFILES_DIR` | پوشه پروفایل‌ها را بازنویسی می‌کند. |
| `XDG_DATA_HOME` | ریشه داده کاربر را تغییر می‌دهد. |
| `XDG_STATE_HOME` | ریشه وضعیت کاربر را تغییر می‌دهد. |
| `CNAAX_COLOR` | وقتی truthy باشد styling ANSI را اجبار می‌کند. |
| `CNAAX_NO_COLOR` | وقتی truthy باشد styling ANSI را غیرفعال می‌کند. |

## نسخه‌گذاری

نسخه crate در `Cargo.toml` و `Cargo.lock` قرار دارد. رشته انتشار انسانی در
`src/version.rs` زندگی می‌کند و در `VERSION` تکرار می‌شود. خروجی انتشار،
نصب‌کننده و مستندات از همان نسخه استفاده می‌کنند (`CNAAX 1.3.5`). هنگام انتشار
همه را با هم به‌روزرسانی کنید.

## جستارهای وابسته

- [مرجع خط فرمان](CLI-Reference.md) — فرمان‌ها و پرچم‌ها
- [عیب‌یابی](Troubleshooting.md) — تشخیص زمان اجرا
- [توسعه](Development.md) — مشارکت، تست‌ها و بسته‌بندی انتشار
- [نقشه راه](Roadmap.md) — بسته‌بندی و پوشش کنترل‌های برنامه‌ریزی‌شده
