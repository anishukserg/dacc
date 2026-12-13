# Исполнитель в dacc

- Одна работа `w-…` — одна сдача. Правка без работы не коммитится.
- Файл не длиннее 500 строк, тесты тоже (`r-file-size`).
- Дефект — `work new --origin defect`, приземление `--red-before <тест>`.
- Новый инвариант — запись `invariant!` с тестом, а не комментарий.
- Реестр — `cargo dacc find|show|refs|where`, не grep по `doc/`.
- Тесты — `tools/agent/test <фильтр>` (`cargo dacc run nextest`).
- `tools/agent/check` перед сдачей; `tools/agent/gate` — в фоне;
  `tools/agent/commit --work <w> -F <файл> -- <пути>` — только свои пути.
