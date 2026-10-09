//! `cargo dacc help [--format json]` — машинный контракт инструмента: каждая
//! команда объявляет использование, класс стоимости, мутирование и назначение
//! (RFC-0003). Перечень берётся из таблицы команд [`crate::commands`] — той же,
//! по которой `main` разбирает команды и печатает человеческую справку.

use super::form::json_string;
use super::scan_args;
use crate::code;
use crate::commands::COMMANDS;
use crate::format::Format;
use crate::gate::steps::STEPS;
use crate::work::{usage, Refusal};
use std::ffi::OsString;

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let scan = scan_args(args, "help [--format json]")?;
    if scan.position.is_some() || scan.status.is_some() || scan.file.is_some() || scan.check {
        return Err(usage(code::USAGE, "help [--format json]"));
    }
    match scan.format {
        Format::Xml => {
            return Err(usage(
                code::FORMAT_CHOICE,
                "xml is supported by map and where",
            ))
        }
        Format::Json => {
            let mut out = String::from("{\"schema\": \"dacc-help\", \"commands\": [");
            for (i, command) in COMMANDS.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!(
                    "{{\"command\": {}, \"usage\": {}, \"cost\": {}, \"mutates\": {}, \"purpose\": {}, \"answer\": {}}}",
                    json_string(command.name),
                    json_string(&command.usage_line()),
                    json_string(command.cost.name()),
                    command.mutating,
                    json_string(command.purpose),
                    json_string(command.answer.name())
                ));
            }
            // Предмет шага калитки (решение 59) — дополнение к контракту.
            out.push_str("], \"gate_steps\": [");
            for (i, (name, subject)) in STEPS.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!(
                    "{{\"step\": {}, \"name\": {}, \"subject\": {}}}",
                    i + 1,
                    json_string(name),
                    json_string(subject.name())
                ));
            }
            out.push_str("]}\n");
            println!("{out}");
        }
        Format::Text => {
            for command in COMMANDS {
                let mutates = if command.mutating { " [mutates]" } else { "" };
                println!(
                    "{} — {} ({}){mutates}",
                    command.usage_line(),
                    command.purpose,
                    command.cost.name()
                );
            }
            for (i, (name, subject)) in STEPS.iter().enumerate() {
                println!("gate step {} {name} — subject: {}", i + 1, subject.name());
            }
        }
    }
    Ok(0)
}
