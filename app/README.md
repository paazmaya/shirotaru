# Shirotaru training app

Flutter app for Android, iOS, the browser and Windows. See the repository
README for set-up, code generation and the test commands, and `plan.md` §15
for the specification.

```
lib/
├── main.dart        bootstrap: storage, Rust core, ProviderScope
├── app.dart         theme, language, motion and lifecycle from the settings
├── core/            bridge, connection, l10n, logging, router, storage
├── widgets/         shared components (plan.md §15.6)
└── features/        sessions, settings, about, onboarding, common (more to come)
```
