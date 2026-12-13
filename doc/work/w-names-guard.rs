use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-names-guard",
    title: NonEmptyStr::new("Страж имён: список включён с исключением границы, обход проверки истории закрыт"),
    slice: crate::slice::s_1_1_0_private_names,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_081),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Локальный список .git/info/dacc-external-names включается тем же приземлением: он содержит общее начало имён пилотов A, C и E (а не только их полные имена), имя пилота B и имя инструмента D (пять проектов решения 81: пилоты A, B, C, E и инструмент D). Шаг калитки external names судит дерево проверяемого коммита и находит сокращённую форму — голое общее начало в имени крейта, члена или id правила; pre-push судит коммиты, которых нет у удалённого репозитория (для новой ветки — `<локальная> --not --remotes=<удалённый>`, как landings_pass), по содержимому дерева каждого. Исключение — ровно перечень файлов границы решения 81, doc/names-boundary.txt (константа layout::NAMES_BOUNDARY, 17 путей): по пути в строке, `#` — комментарий, не маска каталога; перечень читается из проверяемого дерева (шаг) и из каждого проверяемого коммита (pre-push), файл из перечня пропускается целиком, сам перечень называет имена в путях и пропускается по константе; нет перечня — нет исключений. Обход `* -diff` закрыт: history_is_clean (crates/dacc-cli/src/hooks/pre_push.rs) ищет через git grep -a и отбрасывает двоичное по нулевому байту среди первых 8000, как шаг калитки, поэтому атрибут в .gitattributes коммита или в .git/info/attributes текстовый файл с именем не прячет; тесты в crates/dacc-cli/tests/names_boundary.rs, красные до правки: diff_attribute_in_info_attributes_does_not_hide_a_name, diff_attribute_in_gitattributes_of_the_commit_does_not_hide_a_name и new_branch_is_judged_by_commits_missing_on_the_remote."),
);
