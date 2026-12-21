use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-cycles-use-edges",
    title: NonEmptyStr::new("Шаг циклов видит только связи `use crate::…` верхнего уровня файла"),
    violated: NonEmptyStr::new(
        "Шаг cycles отказывает на модуле, вошедшем в цикл, но рёбра графа строит rustqual 1.8.3 только по `use crate::<модуль>…` верхнего уровня файла; связь путём (`crate::x::f()`), `use super::x` из модуля верхнего уровня, `use` внутри функции или встроенного `mod {}` ребра не дают; цикл, одна сторона которого записана так, шаг не видит (проба 2026-12-22: a↔b, одна сторона путём — `cycles: []`), а перенос `use` в путь выводит модуль из базы, не разрывая цикл; на дереве так не виден цикл fold↔void в dacc-journal (fold.rs зовёт `crate::void::resolve` путём, void.rs импортирует `crate::fold`)"
    );
    status: LimitationStatus::Accepted(NonEmptyStr::new(
        "Выпуск 1.2: шаг cycles — храповик по рёбрам, которые строит rustqual 1.8.3; рёбра по путям требуют своего разбора путей `crate::` и `super::` — отдельная работа после 1.2. Работа, разрывающая цикл, разрывает его по смыслу, а не переносом `use` в путь; это проверяет её ревью."
    ))
);
