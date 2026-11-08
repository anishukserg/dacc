use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-1-1-0-private-names",
    title: NonEmptyStr::new("Публикация 1.1.0: имена закрытых проектов владельца не входят в проект"),
    thrust: crate::thrust::t_self_work,
    outcome: NonEmptyStr::new(
        "Имена закрытых проектов владельца не стоят в проекте (решение 81), кроме трёх идентификаторов, которые записаны в журнале и не переименовываются: s-nerpa-pilot-doc, w-nerpa-pilot-doc и s-pilot-angarabase. Три работы. w-names-shipped: каждый файл, который cargo package --list называет для любого из 11 публикуемых крейтов, свободен от имён и от содержимого, скопированного из журналов этих проектов (настоящие имена тестов и путей крейтов, имена переменных окружения, строки журналов, списки членов), и тесты разбора сохраняют силу на синтетических данных той же формы. w-names-tree: остальное дерево свободно от имён за вычетом границы — тексты записей реестра, сайт, CHANGELOG.md, DACC.md, README, руководство перехода, tools и .cargo. w-names-guard: список .git/info/dacc-external-names включён с исключением ровно границы, обход `* -diff` у git grep -I в проверке истории pre-push закрыт, и включение стоит после push существующей истории владельцем. Историю не переписывают."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Contract,
);
