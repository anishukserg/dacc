use dacc_core::{BlastRadius, NonEmptyStr};

dacc_work::slice!("s-component-completeness",
    title: NonEmptyStr::new("Полнота: каждый член рабочего пространства — запись component!"),
    thrust: crate::thrust::t_project_model,
    outcome: NonEmptyStr::new(
        "Запись component! относит член к подсистеме и владельцу; член без записи — ошибка сборки реестра с именем крейта, запись на исчезнувший член не компилируется; where --file отвечает подсистемой и владельцем для любого файла члена."
    ),
    specification: crate::rfc::rfc_2026_001,
    max_radius: BlastRadius::Crate,
);
