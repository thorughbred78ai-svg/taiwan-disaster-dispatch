# Changelog

All notable changes to taiwan-disaster-dispatch are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [Unreleased]

- Homepage entry card for recently added API features (synthetic editable example, bilingual, cannot_judge labelled).
- Emergency-team workflow API (alert/notify/dispatch/evacuate/recovery, human approval).
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.

- docs: demo/screenshot/docs entry strengthening (DEMO guide, refreshed screenshot).

- Added dispatch plan API (priority/greedy/ETA/human approval/audit).
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
