use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-ceremony-friction",
    title: NonEmptyStr::new("Налог церемонии: страж in-flight контента, алиас дерева и цена ритуала"),
    thrust: crate::thrust::t_reduce_tax,
    outcome: NonEmptyStr::new(
        "Коммит контентных путей started-работы получает от калитки явный ответ с именем работы и порядком — снимок ревью до правки либо приземление одним коммитом; молчаливое прохождение исключено тестом кейса w-cfg-test-stmt. Вызов инструмента в дереве — cargo dacc: алиас .cargo/config.toml вместо cargo run и вместо глобальной установки бинараря. Коммит записей реестра проходит короткий ярус калитки, ограничение можно принять с причиной, а cargo dacc emit all перепорождает всё порождаемое (решение 77)."
    ),
    specification: crate::rfc::rfc_2026_002,
    max_radius: BlastRadius::Crate,
);
