//! Строка снимка рабочего пространства 1.2.0 для тестов скана: единственное написание восьми
//! полей через табуляцию. Подключается модулем `support/` самого помощника, который строит
//! снимок (`registry_build`, `rule_fixture`, `third_party_fixture`).

/// Строка члена: имя, каталог, корень цели `src/lib.rs` и значения полей `lints=`, `build=`,
/// `deps=`, `ext=` и `publish=` (`yes` или `no`) в этом порядке.
pub(crate) fn row(name: &str, dir: &str, [lints, build, deps, ext, publish]: [&str; 5]) -> String {
    format!(
        "{name}\t{dir}\tsrc/lib.rs\tlints={lints}\tbuild={build}\tdeps={deps}\text={ext}\tpublish={publish}\n"
    )
}
