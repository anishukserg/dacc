//! Поддержка группы `read_cases`: минимальный реестр, который читают сценарии слоя доступа.

use crate::common;

use common::TempRepo;

/// Реестр с направлением, срезом и работой — минимальный предмет карты.
pub(crate) fn registry_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "doc/taxonomy.rs",
        "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli, Work],\n}\n",
    );
    repo.write(
        "doc/thrust/t-001.rs",
        "dacc_work::thrust!(\"t-001\",\n    title: NonEmptyStr::new(\"Первое направление\"),\n    outcome: NonEmptyStr::new(\"Исход первого направления.\"),\n);\n",
    );
    repo.write(
        "doc/slice/s-001.rs",
        "dacc_work::slice!(\"s-001\",\n    title: NonEmptyStr::new(\"Первый срез\"),\n    thrust: crate::thrust::t-001,\n    outcome: NonEmptyStr::new(\"Исход первого среза.\"),\n    specification: crate::rfc::rfc-001,\n    max_radius: BlastRadius::Crate,\n);\n",
    );
    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(\"w-001\",\n    title: NonEmptyStr::new(\"Первая работа\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Specification(crate::rfc::rfc-001),\n    taxon: taxon!(Subsystem, Cli),\n    radius: BlastRadius::Local,\n    outcome: NonEmptyStr::new(\"Исход первой работы.\"),\n);\n",
    );
    repo.write("doc/adr/adr-001.rs", "adr!(status: DocStatus::Active,);\n");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): реестр"]);
    repo
}
