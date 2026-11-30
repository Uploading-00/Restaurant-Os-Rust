# المساهمة

شكراً لمساعدتك في تطوير Restaurant OS.

## سير العمل

1. أنشئ فرعاً من أحدث `main`.
2. ابدأ باختبار فاشل للسلوك الذي ستغيّره.
3. نفّذ أصغر شريحة عامودية قابلة للاختبار.
4. شغّل الاختبارات وClippy والتنسيق والبناء المناسب.
5. أرسل Pull Request واذكر السلوك المتغير والأمر المستخدم للتحقق.

## اختبارات المشروع

```bash
export DATABASE_URL=postgres://ros:ros@127.0.0.1:5433/ros
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
npm --prefix web test
npm --prefix web run typecheck
npm --prefix web run build
```

## الحدود

- لا تعدّل `apps/` أو `packages/` عند العمل في النسخة الموازية.
- كل الكتابات تتم بعزل tenant/branch وتسجيل audit عند وجود عملية تجارية.
- لا تضف أسراراً أو قواعد بيانات حقيقية أو رموز جلسات إلى الاختبارات أو المستودع.
