//! Lectura de /proc y cálculo de porcentajes de CPU y RAM.

use std::fmt;
use std::fs;

/// Contadores acumulados de la línea agregada `cpu` de /proc/stat (en jiffies).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuTimes {
    pub idle: u64,
    pub total: u64,
}

/// Extrae los contadores de la línea `cpu ` (agregado de todos los núcleos).
pub fn parse_cpu_times(stat: &str) -> Option<CpuTimes> {
    let line = stat.lines().find(|l| l.starts_with("cpu "))?;
    // user nice system idle iowait irq softirq steal [guest guest_nice]
    // guest y guest_nice ya están incluidos en user y nice: no se suman.
    let fields = line
        .split_whitespace()
        .skip(1)
        .take(8)
        .map(|f| f.parse::<u64>().ok())
        .collect::<Option<Vec<u64>>>()?;
    if fields.len() < 4 {
        return None;
    }
    let idle = fields[3] + fields.get(4).copied().unwrap_or(0);
    Some(CpuTimes {
        idle,
        total: fields.iter().sum(),
    })
}

/// Porcentaje de CPU ocupada entre dos lecturas. `None` si no ha pasado tiempo
/// o los contadores retroceden.
pub fn cpu_percent(prev: CpuTimes, cur: CpuTimes) -> Option<f32> {
    let total = cur.total.checked_sub(prev.total)?;
    let idle = cur.idle.checked_sub(prev.idle)?;
    if total == 0 || idle > total {
        return None;
    }
    Some((total - idle) as f32 * 100.0 / total as f32)
}

/// Porcentaje de RAM usada: (MemTotal - MemAvailable) / MemTotal.
pub fn parse_mem_percent(meminfo: &str) -> Option<f32> {
    let field = |name: &str| -> Option<u64> {
        meminfo
            .lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    };
    let total = field("MemTotal")?;
    let available = field("MemAvailable")?;
    if total == 0 || available > total {
        return None;
    }
    Some((total - available) as f32 * 100.0 / total as f32)
}

/// Una muestra lista para mostrar; `None` significa "no se pudo leer".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub cpu: Option<f32>,
    pub mem: Option<f32>,
}

impl fmt::Display for Sample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let pct = |v: Option<f32>| match v {
            Some(v) => format!("{:.0}%", v.clamp(0.0, 100.0)),
            None => "--".to_string(),
        };
        write!(f, "CPU {} · RAM {}", pct(self.cpu), pct(self.mem))
    }
}

/// Guarda la lectura anterior de /proc/stat para calcular el delta de CPU.
pub struct Sampler {
    prev: Option<CpuTimes>,
}

impl Sampler {
    /// Toma ya una primera lectura para que la siguiente muestra tenga delta.
    pub fn new() -> Self {
        Self { prev: read_cpu_times() }
    }

    pub fn sample(&mut self) -> Sample {
        let cur = read_cpu_times();
        let cpu = match (self.prev, cur) {
            (Some(prev), Some(cur)) => cpu_percent(prev, cur),
            _ => None,
        };
        self.prev = cur;
        let mem = fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|s| parse_mem_percent(&s));
        Sample { cpu, mem }
    }
}

fn read_cpu_times() -> Option<CpuTimes> {
    parse_cpu_times(&fs::read_to_string("/proc/stat").ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAT_A: &str = "\
cpu  1000 50 300 8000 150 0 20 0 0 0
cpu0 500 25 150 4000 75 0 10 0 0 0
cpu1 500 25 150 4000 75 0 10 0 0 0
intr 123456 0 0
ctxt 987654
";
    // +200 de trabajo (user 150, system 50) y +800 de reposo (idle 750, iowait 50).
    const STAT_B: &str = "\
cpu  1150 50 350 8750 200 0 20 0 0 0
cpu0 575 25 175 4375 100 0 10 0 0 0
";

    const MEMINFO: &str = "\
MemTotal:       16000000 kB
MemFree:         1000000 kB
MemAvailable:    9120000 kB
Buffers:          500000 kB
";

    #[test]
    fn parses_aggregate_cpu_line() {
        let t = parse_cpu_times(STAT_A).expect("línea cpu");
        assert_eq!(t, CpuTimes { idle: 8150, total: 9520 });
    }

    #[test]
    fn guest_columns_are_not_double_counted() {
        let t = parse_cpu_times("cpu  10 0 10 80 0 0 0 0 7 3\n").expect("línea cpu");
        assert_eq!(t.total, 100);
    }

    #[test]
    fn cpu_percent_from_two_readings() {
        let a = parse_cpu_times(STAT_A).expect("A");
        let b = parse_cpu_times(STAT_B).expect("B");
        let pct = cpu_percent(a, b).expect("delta");
        assert!((pct - 20.0).abs() < 0.01, "pct = {pct}");
    }

    #[test]
    fn cpu_percent_rejects_zero_or_backwards_delta() {
        let a = parse_cpu_times(STAT_A).expect("A");
        let b = parse_cpu_times(STAT_B).expect("B");
        assert_eq!(cpu_percent(a, a), None);
        assert_eq!(cpu_percent(b, a), None);
    }

    #[test]
    fn malformed_stat_yields_none() {
        assert_eq!(parse_cpu_times(""), None);
        assert_eq!(parse_cpu_times("cpu0 1 2 3 4\n"), None);
        assert_eq!(parse_cpu_times("cpu  1 2 x 4\n"), None);
        assert_eq!(parse_cpu_times("cpu  1 2 3\n"), None);
    }

    #[test]
    fn mem_percent_uses_total_and_available() {
        let pct = parse_mem_percent(MEMINFO).expect("meminfo");
        assert!((pct - 43.0).abs() < 0.01, "pct = {pct}");
    }

    #[test]
    fn malformed_meminfo_yields_none() {
        assert_eq!(parse_mem_percent(""), None);
        assert_eq!(parse_mem_percent("MemTotal: 100 kB\n"), None);
        assert_eq!(parse_mem_percent("MemTotal: 0 kB\nMemAvailable: 0 kB\n"), None);
        assert_eq!(parse_mem_percent("MemTotal: abc kB\nMemAvailable: 1 kB\n"), None);
    }

    #[test]
    fn display_formats_values_and_placeholders() {
        let s = Sample { cpu: Some(12.4), mem: Some(43.0) };
        assert_eq!(s.to_string(), "CPU 12% · RAM 43%");
        let s = Sample { cpu: None, mem: None };
        assert_eq!(s.to_string(), "CPU -- · RAM --");
    }
}
