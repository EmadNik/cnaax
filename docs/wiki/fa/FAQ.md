# پرسش‌های متداول

<details markdown="1">
<summary><strong>آیا ممیزی موفق یعنی سرور امن است؟</strong></summary>

خیر. CNAAX گزارش می‌دهد که کنترل‌های انتخاب‌شده قبول شدند، شکست خوردند،
پشتیبانی نشدند یا قابل اعمال نبودند. امتیاز یک نشانگر روی کنترل‌های
ارزیابی‌شده است، نه حکم امنیتی. یک میزبان می‌تواند امتیاز 100 داشته باشد در
حالی که کنترل‌ها `UNSUPPORTED` هستند. خلاصه و جزئیات هر کنترل را بخوانید. نگاه
کنید به [مدل ایمنی](Safety-Model.md).

</details>

<details markdown="1">
<summary><strong>آیا <code>cnaax audit</code> چیزی را تغییر می‌دهد؟</strong></summary>

خیر. `detect`، `audit`، `verify`، `plan`، `history`، `show`، فرمان‌های
list/validate و TUI فقط‌خواندنی‌اند. فقط `apply` و `rollback` میزبان را تغییر
می‌دهند و هر دو تراکنشی‌اند.

</details>

<details markdown="1">
<summary><strong>آیا به root نیاز دارم؟</strong></summary>

ممیزی‌ها غیرممتاز اجرا می‌شوند اما با دقت کمتر: بخشی از پیکربندی SSH، وضعیت
فایروال و فراداده فایل‌ها بدون root خواندنی نیست. `apply` و `rollback` برای
فایل‌ها و سرویس‌های هدف و پوشه وضعیت به دسترسی نیاز دارند. وقتی نتیجه مبنای
تصمیم است از `sudo` استفاده کنید.

</details>

<details markdown="1">
<summary><strong>چگونه CNAAX را نصب کنم؟</strong></summary>

از `.deb` انتشار روی Debian/Ubuntu، از `.rpm` انتشار روی Fedora و سیستم‌های
سازگار با RHEL، یا از `.tar.gz` قابل‌حمل برای نصب کاربری یا بدون مدیر بسته
استفاده کنید. مصنوعات آماده باینری‌های استاتیک Linux x86_64 هستند و به Rust یا
Cargo نیاز ندارند. آن‌ها را با `scripts/package-release.sh` بسازید و پیش از نصب
`SHA256SUMS` را بررسی کنید. نگاه کنید به [نصب و ساخت](Install-and-Build.md) و
`docs/release/INSTALL.md`.

</details>

<details markdown="1">
<summary><strong>تفاوت پروفایل و نقش چیست؟</strong></summary>

پروفایل انتخاب می‌کند **کدام قواعد** ارزیابی شوند. نقش تصمیم می‌گیرد **آیا یک
قاعده انتخاب‌شده** به این نوع میزبان اعمال می‌شود. یک پروفایل می‌تواند قاعده
SSH را شامل شود که نقش `container-host` آن را `NOT_APPLICABLE` می‌کند. نگاه
کنید به [پروفایل‌ها](Profiles.md) و [نقش‌های سرور](Server-Roles.md).

</details>

<details markdown="1">
<summary><strong><code>apply --safe</code> چه چیزی را نگه می‌دارد؟</strong></summary>

فقط مواردی با حداقل یک کنش، `change_risk: LOW`، ریسک قفل `LOW` یا
تنظیم‌نشده، بدون نیاز به تأیید و با بازگردانی در دسترس. در 1.3.5 این مجموعه
`FS-001`، `FS-002`، `SUDO-001`، `SSH-003` و `SSH-004` است وقتی شکست بخورند.
فیلتر مرجع است؛ ابتدا `cnaax plan` را برای دیدن مجموعه کامل اجرا کنید. نگاه
کنید به [مدل ایمنی](Safety-Model.md).

</details>

<details markdown="1">
<summary><strong>چرا SSH-001 شکست می‌خورد وقتی SSH را تغییر نداده‌ام؟</strong></summary>

بیشتر توزیع‌ها `PermitRootLogin` را به‌طور پیش‌فرض `prohibit-password`
می‌گذارند. کنترل `no` می‌خواهد، بنابراین میزبان تنظیم‌نشده شکست می‌خورد. این
هدف قاعده است: پیش‌فرض فعلی را قابل مشاهده می‌کند، نه اینکه آن را قابل قبول
فرض کند.

</details>

<details markdown="1">
<summary><strong>چرا <code>MaxAuthTries</code> روی میزبان پیش‌فرض شکست می‌خورد؟</strong></summary>

OpenSSH پیش‌فرض `6` دارد؛ `CNAAX-SSH-004` حداکثر `4` می‌خواهد. بررسی از
مقایسه عددی `lte` استفاده می‌کند، پس `4` قبول و `5` شکست است.

</details>

<details markdown="1">
<summary><strong>آیا می‌توانم قاعده و پروفایل خودم را اضافه کنم؟</strong></summary>

بله. قواعد و پروفایل‌ها داده YAML بارگذاری‌شده در زمان اجرا هستند. قاعده‌ای
زیر `rules/` اضافه کنید، آن را به پروفایل اضافه کنید و با
`cnaax rules validate` و `cnaax profile validate` اعتبارسنجی کنید. قاعده جدید
فقط می‌تواند از هندلرهای موجود استفاده کند؛ رفتار جدید به کد موتور نیاز دارد.
نگاه کنید به [قواعد و هندلرها](Rules-and-Handlers.md).

</details>

<details markdown="1">
<summary><strong>آیا TUI تغییرات را اعمال می‌کند؟</strong></summary>

خیر. داشبورد فقط‌خواندنی است. از `cnaax plan` و `cnaax apply` در CLI استفاده
کنید. TUI کلید apply ندارد و هرگز افزایش دسترسی نمی‌خواهد.

</details>

<details markdown="1">
<summary><strong>CNAAX وضعیت و پشتیبان‌ها را کجا نگه می‌دارد؟</strong></summary>

`/var/lib/cnaax` هنگام اجرا به‌عنوان root؛ `~/.local/state/cnaax` (یا
`$XDG_STATE_HOME/cnaax`) در غیر این صورت. پشتیبان‌ها زیر
`transactions/<id>/backups/` هستند. وضعیت پس از حذف بسته بومی و حذف نصب
می‌ماند تا بازگردانی ممکن باشد؛ نصب‌های اسکریپتی می‌توانند از
`uninstall-purge` استفاده کنند، اما بسته‌های بومی برای پاک‌سازی تاریخچه
`/var/lib/cnaax` را دستی حذف می‌کنند.

</details>

<details markdown="1">
<summary><strong>چگونه خروجی ماشین‌خوان بگیرم؟</strong></summary>

از `--json` با `detect`، `audit`، `verify`، `plan`، `history`، `show`،
`rules list` یا `profile list` استفاده کنید. JSON هرگز رنگی نیست. `apply` و
`rollback` خلاصه تراکنش چاپ می‌کنند؛ برای داده ساخت‌یافته تراکنش از
`show <id> --json` یا `history --json` استفاده کنید. نگاه کنید به
[مرجع خط فرمان](CLI-Reference.md).

</details>

<details markdown="1">
<summary><strong>کدام توزیع‌های لینوکس پشتیبانی می‌شوند؟</strong></summary>

لینوکس مدرن مبتنی بر systemd، با دروازه‌های پلتفرم عرضه‌شده برای Debian،
Ubuntu، Fedora و توزیع‌های سازگار با RHEL. پلتفرم‌های دیگر `UNSUPPORTED` گزارش
می‌شوند، نه حدس.

</details>

<details markdown="1">
<summary><strong>آیا CNAAX میزبان‌های راه دور را مدیریت می‌کند یا agent است؟</strong></summary>

خیر. به‌صورت محلی اجرا می‌شود، میزبان محلی را ممیزی می‌کند و هیچ فراخوانی
شبکه‌ای ندارد. نه daemon دارد و نه control plane راه دور.

</details>

<details markdown="1">
<summary><strong>اگر یک اصلاح شکست بخورد چه می‌شود؟</strong></summary>

مورد بی‌درنگ از پشتیبان‌هایش بازگردانی می‌شود. اگر بازگردانی موفق باشد مورد
`ROLLBACK_COMPLETED` می‌شود و اجرا با موارد مستقل ادامه می‌یابد؛ اگر بازگردانی
شکست بخورد اجرا متوقف و تراکنش `FAILED` می‌شود. نگاه کنید به
[تراکنش‌ها و بازگردانی](Transactions-and-Rollback.md).

</details>

<details markdown="1">
<summary><strong>آیا بازگردانی هر چیزی را undo می‌کند؟</strong></summary>

پشتیبان‌های ثبت‌شده یک تراکنش را بازمی‌گرداند و فایل‌های معمولی ایجادشده توسط
آن تراکنش را حذف می‌کند. تغییرات خارج از CNAAX را برنمی‌گرداند و ویرایش‌های
بعدی همان فایل‌ها را با محتوای پیش از تراکنش بازنویسی می‌کند. آن را بازیابی
عامدانه بدانید، نه undo عمومی.

</details>

<details markdown="1">
<summary><strong>چرا امتیاز بین اجراها تغییر می‌کند؟</strong></summary>

امتیاز کنترل‌های ارزیابی‌شده و یافته‌ها را بازتاب می‌دهد. `WARN` جریمه شدت را
نصف می‌کند؛ `UNSUPPORTED`، `NOT_APPLICABLE`، `ERROR` و `SKIPPED` سهمی ندارند.
پروفایل، نقش یا سطح دسترسی متفاوت تعیین می‌کند کدام کنترل‌ها ارزیابی شوند.

</details>

<details markdown="1">
<summary><strong>کدهای خروج چیست؟</strong></summary>

`0` برای عملیات تکمیل‌شده، شامل ممیزی با یافته به‌طور پیش‌فرض؛ `1` برای خطای
زمان اجرا یا کاربرد مانند نقش یا فرمان ناشناخته، یا ممیزی منطبق با سیاست
اختیاری `--exit-code` / `--fail-on`؛ `2` برای فرمان گمشده، شناسه تراکنش گمشده
یا شکست تجزیه پرچم. `--fail-on` از `fail`، `warn`، `error`، `unsupported`،
`skipped`، `not-applicable`، `any` و آستانه‌های شدت پشتیبانی می‌کند. نگاه کنید
به [مرجع خط فرمان](CLI-Reference.md).

</details>

<details markdown="1">
<summary><strong>چه مجوزی بر CNAAX اعمال می‌شود؟</strong></summary>

مجوز منبع CNAAX (CSL) 1.0 Draft. استفاده، تغییر و توزیع غیرتجاری تحت شرایط آن
مجاز است. استفاده تجاری به اجازه کتبی پیشین دارنده حق تکثیر نیاز دارد. نگاه
کنید به [مجوز](Licensing.md).

</details>

<details markdown="1">
<summary><strong>چگونه کامل حذف کنم؟</strong></summary>

```sh
# بسته‌های بومی (حذف باینری، داده و مستندات)
sudo apt remove cnaax        # Debian/Ubuntu؛ apt purge هم کار می‌کند
sudo dnf remove cnaax        # Fedora/RHEL-compatible

# نصب‌های منبع یا آرشیو انتشار
sudo make uninstall          # حذف فایل‌ها، حفظ وضعیت برای بازگردانی
sudo make uninstall-purge    # حذف وضعیت هم (نیازمند تأیید)
```

حذف بسته بومی همیشه `/var/lib/cnaax` را نگه می‌دارد؛ فقط وقتی تاریخچه تراکنش و
پشتیبان‌ها دیگر لازم نیست آن را دستی حذف کنید. نگاه کنید به
[نصب و ساخت](Install-and-Build.md).

</details>

<details markdown="1">
<summary><strong>CNAAX چیست؟ آیا سرواژه است؟</strong></summary>

CNAAX یک نام ابداعی برای پروژه است، نه سرواژه، و بسط اجباری ندارد. به کل
پروژه، باینری CLI، زبان قواعد و مستندات اشاره می‌کند.

</details>

<details markdown="1">
<summary><strong>تفاوت امتیاز، پوشش و رتبه چیست؟</strong></summary>

امتیاز نشانگر عددی وضعیت روی کنترل‌های ارزیابی‌شده است. `coverage` ثبت می‌کند
چند کنترل انتخاب‌شده واقعاً ارزیابی شده‌اند (`PASS`، `FAIL` و `WARN`) در برابر
`NOT_APPLICABLE`، `UNSUPPORTED`، `ERROR` یا `SKIPPED`. `grade` هر دو را خلاصه
می‌کند: پوشش جزئی با `(PARTIAL)` نشان داده می‌شود و هرگز نمی‌تواند `EXCELLENT`
نمایش دهد؛ نبود کنترل ارزیابی‌شده `NO EVALUATED CONTROLS` گزارش می‌شود. خروجی
انسان، TUI و JSON از همان مقادیر استفاده می‌کنند. نگاه کنید به
[مرجع خط فرمان](CLI-Reference.md).

</details>

<details markdown="1">
<summary><strong>محدودیت‌های فعلی CNAAX چیست؟</strong></summary>

CNAAX 1.3.5 دوازده کنترل متمرکز بر مجوز فایل‌ها، حساب‌های UID 0، SSH، وضعیت
systemd، IPv4 forwarding و تشخیص فایروال عرضه می‌کند. این ابزار یک بنچمارک
کامل CIS/STIG نیست و تغییر بسته‌ها، بازنویسی فایروال، حذف کاربر یا فرمان دلخواه
پوسته را اعمال نمی‌کند. ممیزی بدون دسترسی ممتاز دقت مشاهده کمتری دارد و آن را
در جزئیات نتیجه گزارش می‌کند. فقط میزبان محلی را ممیزی و تغییر می‌دهد، ناوگان
راه دور را مدیریت نمی‌کند و گواهی انطباق نیست. برای پوشش اولویت‌دار آینده به
[نقشه راه](Roadmap.md) نگاه کنید.

</details>

## جستارهای وابسته

- [واژه‌نامه](Glossary.md) — تعاریف دقیق
- [عیب‌یابی](Troubleshooting.md) — پیام‌های خطای مشخص
- [مجوز](Licensing.md) — شرایط CSL به زبان عملیاتی
- [نقشه راه](Roadmap.md) — پوشش اولویت‌دار آینده
