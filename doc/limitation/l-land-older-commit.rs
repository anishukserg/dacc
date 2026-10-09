use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-land-older-commit",
    title: NonEmptyStr::new("work land --commit не приземляет коммит старше журнала HEAD"),
    violated: NonEmptyStr::new(
        "Приземление коммита, после которого журнал уже дописан, проверяет дописывание журнала относительно родителя этого коммита, а не HEAD: work land --commit <ревизия> работает для любого коммита работы (решения 15 и 33)."
    ),
);
