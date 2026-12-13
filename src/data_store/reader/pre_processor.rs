use std::io::Result;
use std::sync::LazyLock;
use regex::Regex;

static RE_DATA_FILE_VERSION: LazyLock<Regex> = LazyLock::new(
    || Regex::new(r"^#\s*define\s+([A-Za-z0-9_]+)_DATA_FILE_VERSION\s+(.*)$").unwrap());
static RE_PRE_PROCESSOR_DEFINE: LazyLock<Regex> = LazyLock::new(
    || Regex::new(r"^#\s*define\s+([A-Za-z0-9_]+)\s+(.*)$").unwrap());
static RE_PRE_PROCESSOR_IF: LazyLock<Regex> = LazyLock::new(
    || Regex::new(r"^#\s*if\s+(.*)$").unwrap());
static RE_PRE_PROCESSOR_ELIF: LazyLock<Regex> = LazyLock::new(
    || Regex::new(r"^#\s*elif\s+(.*)$").unwrap());
static RE_PRE_PROCESSOR_ELSE: LazyLock<Regex> = LazyLock::new(
    || Regex::new(r"^#\s*else\s*(.*)$").unwrap());
static RE_PRE_PROCESSOR_ENDIF: LazyLock<Regex> = LazyLock::new(
    || Regex::new(r"^#\s*endif\s*(.*)$").unwrap());

pub enum PreProcessorLine<'a> {
    Define { name: &'a str, value: &'a str },
    If { value: &'a str },
    Elif { value: &'a str },
    Else { value: &'a str },
    Endif { value: &'a str },
    Other { line: &'a str },
}

pub fn get_data_file_version(line: &str) -> Result<Option<(&str, &str)>> {
    if let Some((_, [prefix, value])) = RE_DATA_FILE_VERSION.captures(line).map(|caps| caps.extract()) {
        Ok(Some((prefix, value)))
    } else {
        Ok(None)
    }
}

pub fn parse_line<'a>(line: &'a str) -> Result<PreProcessorLine<'a>> {
    // #define <name> <value>
    if let Some((_, [name, value])) = RE_PRE_PROCESSOR_DEFINE.captures(line).map(|caps| caps.extract()) {
        return Ok(PreProcessorLine::Define { name, value })
    }

    // #if <value>
    if let Some((_, [value])) = RE_PRE_PROCESSOR_IF.captures(line).map(|caps| caps.extract()) {
        return Ok(PreProcessorLine::If { value })
    }

    // #if <value>
    if let Some((_, [value])) = RE_PRE_PROCESSOR_ELIF.captures(line).map(|caps| caps.extract()) {
        return Ok(PreProcessorLine::Elif { value })
    }

    // #if <value>
    if let Some((_, [value])) = RE_PRE_PROCESSOR_ELSE.captures(line).map(|caps| caps.extract()) {
        return Ok(PreProcessorLine::Else { value })
    }

    // #if <value>
    if let Some((_, [value])) = RE_PRE_PROCESSOR_ENDIF.captures(line).map(|caps| caps.extract()) {
        return Ok(PreProcessorLine::Endif { value })
    }

    Ok(PreProcessorLine::Other { line })
}
