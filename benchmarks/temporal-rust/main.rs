// Benchmark temporal isolado: não contém algoritmos científicos do EMERGENCE.
// Linux; sem crates externas. Compilar com rustc --edition=2021 -O.
use std::{cmp::Reverse, collections::BinaryHeap, env, fs, hint::{black_box, spin_loop},
    io::{self, Write}, process::{Child, Command, Stdio}, thread, time::{Duration, Instant}};

const PERIODS_NS: [u64; 14] = [10, 50, 100, 500, 1_000, 5_000, 10_000, 100_000,
    1_000_000, 2_000_000, 5_000_000, 10_000_000, 20_000_000, 50_000_000];
const UNITS: [(&str, u64); 4] = [("ns", 1), ("ps", 1_000), ("fs", 1_000_000), ("as", 1_000_000_000)];
fn ns(d: Duration) -> u64 { u64::try_from(d.as_nanos()).unwrap() }
fn flush() { io::stdout().flush().unwrap(); }
fn quantile(sorted: &[u64], per_mille: usize) -> u64 {
    sorted[(sorted.len()-1)*per_mille/1000]
}
fn clock_probe(phase: &str) {
    let mut deltas = Vec::with_capacity(100_000);
    let mut prev = Instant::now();
    for _ in 0..100_000 {
        let t = Instant::now();
        deltas.push(ns(t.saturating_duration_since(prev)));
        prev = t;
    }
    deltas.sort_unstable();
    let zeros = deltas.partition_point(|&x| x == 0);
    let min_positive = deltas.get(zeros).copied().unwrap_or(0);
    println!("CLOCK,{phase},n={},min_positive_ns={},p50_ns={},p99_ns={},max_ns={},zeros={}",
        deltas.len(), min_positive, quantile(&deltas,500), quantile(&deltas,990), deltas[deltas.len()-1],zeros);
    flush();
}
fn deadlines(phase: &str, period: u64) {
    let count = (150_000_000 / period).clamp(20, 100_000) as usize;
    let interval = Duration::from_nanos(period);
    let mut next = Instant::now() + Duration::from_millis(1);
    let mut latencies = Vec::with_capacity(count);
    let mut missed = 0usize;
    let mut acc = 0u64;
    for id in 0..count {
        while Instant::now() < next { spin_loop(); }
        acc = black_box(acc.wrapping_add(black_box(id as u64)));
        let done = Instant::now();
        let delay = ns(done.saturating_duration_since(next));
        missed += usize::from(delay >= period);
        latencies.push(delay);
        next += interval;
    }
    black_box(acc);
    latencies.sort_unstable();
    println!("DEADLINE,{phase},period_ns={period},n={count},miss={missed},p50_ns={},p99_ns={},p999_ns={},max_ns={}",
        quantile(&latencies,500),quantile(&latencies,990),quantile(&latencies,999),latencies[count-1]);
    flush();
}
// Mesmos eventos, mesma ordem, mesmos 64 bits; só muda a unidade do timestamp.
// A fila abaixo é apenas um instrumento diagnóstico, não o desenho do motor.
fn logical(phase: &str, unit: &str, scale: u64, repetition: usize) {
    const COUNT: u32 = 500_000;
    const WINDOW: u32 = 1024;
    const STEP_NS: u64 = 1_000;
    fn event(id: u32, scale: u64) -> (u64,u32) {
        // Pares com simultaneidade exata; prioridade de id é somente do teste sintético.
        let q = if id % 16 == 1 { id-1 } else { id };
        ((1_000_000_000 + u64::from(q)*STEP_NS)*scale,id)
    }
    let scale = black_box(scale);
    let mut heap = BinaryHeap::with_capacity(WINDOW as usize);
    for id in 0..WINDOW { heap.push(Reverse(event(id,scale))); }
    let start = Instant::now();
    let mut digest = 0u64;
    for expected in 0..COUNT {
        let Reverse((t,id)) = heap.pop().unwrap();
        assert_eq!(id,expected);
        assert_eq!((t,id),event(expected,scale));
        digest = digest.rotate_left(5) ^ u64::from(id);
        let incoming = expected + WINDOW;
        if incoming < COUNT { heap.push(Reverse(event(incoming,scale))); }
    }
    let elapsed = ns(start.elapsed());
    black_box(digest);
    let span_ns = u64::from(COUNT)*STEP_NS;
    assert!(heap.is_empty());
    println!("LOGICAL,{phase},unit={unit},repetition={repetition},count={COUNT},physical_span_ns={span_ns},elapsed_ns={elapsed},events_per_s={:.0},rt_factor={:.6},digest={digest}",
        f64::from(COUNT)*1e9/elapsed as f64,elapsed as f64/span_ns as f64);
    flush();
}
fn measure(phase: &str) {
    clock_probe(phase);
    for period in PERIODS_NS { deadlines(phase,period); }
    for rep in 0..3 {
        for j in 0..UNITS.len() {
            let (unit,scale) = UNITS[(j+rep)%UNITS.len()];
            logical(phase,unit,scale,rep);
        }
    }
}
fn cpus() -> Vec<u32> {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let list = status.lines().find_map(|l| l.strip_prefix("Cpus_allowed_list:")).unwrap().trim();
    let mut result = Vec::new();
    for item in list.split(',') {
        if let Some((a,b)) = item.split_once('-') {
            let a: u32 = a.parse().unwrap(); let b: u32 = b.parse().unwrap();
            result.extend(a..=b);
        } else { result.push(item.parse().unwrap()); }
    }
    assert!(!result.is_empty());
    result
}
fn child_args(cpu: u32, mode: &str, phase: &str) -> Command {
    let mut c = Command::new("taskset");
    c.arg("-c").arg(cpu.to_string()).arg(env::current_exe().unwrap()).arg(mode).arg(phase);
    c
}
struct Workers(Vec<Child>);
impl Drop for Workers {
    fn drop(&mut self) {
        for c in &mut self.0 { let _ = c.kill(); }
        for c in &mut self.0 { let _ = c.wait(); }
    }
}
fn process_stats(phase: &str) {
    let stat = fs::read_to_string("/proc/stat").unwrap_or_default();
    for line in stat.lines().take_while(|x| x.starts_with("cpu")) {
        println!("CPUSTAT,{phase},{}",line.split_whitespace().collect::<Vec<_>>().join(","));
    }
    flush();
}
fn run_measure(cpu: u32, phase: &str) {
    process_stats(&format!("{phase}_start"));
    let status = child_args(cpu,"--measure",phase).status().unwrap();
    assert!(status.success(),"measurement failed: {phase}");
    process_stats(&format!("{phase}_end"));
}
fn main() {
    let args: Vec<_> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--burn") => {
            let mut x = 1u64;
            loop { x = black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1)); }
        }
        Some("--measure") => measure(&args[2]),
        None => {
            let allowed = cpus();
            let cpu = allowed[0];
            println!("META,cpus={:?},benchmark_cpu={cpu}",allowed);
            for p in ["/sys/fs/cgroup/cpu.max","/sys/fs/cgroup/memory.max","/proc/sys/kernel/sched_rt_runtime_us"] {
                if let Ok(x) = fs::read_to_string(p) { println!("META,{p}={}",x.trim()); }
            }
            flush();
            run_measure(cpu,"baseline_before");
            {
                let mut workers = Workers(Vec::new());
                for c in &allowed {
                    workers.0.push(child_args(*c,"--burn","load")
                        .stdout(Stdio::null()).stderr(Stdio::inherit()).spawn().unwrap());
                }
                thread::sleep(Duration::from_millis(200));
                for c in &mut workers.0 { assert!(c.try_wait().unwrap().is_none(),"stress worker exited"); }
                println!("META,load_workers={}",workers.0.len()); flush();
                run_measure(cpu,"contended");
            }
            thread::sleep(Duration::from_millis(200));
            run_measure(cpu,"baseline_after");
        }
        _ => panic!("unknown argument")
    }
}
