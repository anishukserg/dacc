use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-tool-version-drift",
    title: NonEmptyStr::new("Установленный бинарник расходился с деревом без отказа"),
    violated: NonEmptyStr::new(
        "состояние имеет историю (инвариант 3): журнал сворачивается реестром дерева; бинарник другой версии пишет формат, который реестр не сворачивает, и отвечает unknown command на директивы дерева — расхождение обнаруживается повреждением, а не отказом инструмента"
    );
    status: LimitationStatus::Resolved(crate::work::w_tool_version_check)
);
