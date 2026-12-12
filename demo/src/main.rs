use fframes::{
    AudioMap, Duration, EncoderOptions, FFramesContext, Frame, RenderOptions, Svgr, Video, cli,
    svgr,
};
use std::process::ExitCode;

use serde_json::Value;
use std::sync::LazyLock;

static REPORT: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../report.json")).unwrap());

const SANS: &str = "Arial, Liberation Sans, DejaVu Sans";
const MONO: &str = "Menlo, Liberation Mono, DejaVu Sans Mono";
const PAPER: &str = "#f3f8ff";
const MUTED: &str = "#a3b8cd";
const GOLD: &str = "#ffcc66";
const CYAN: &str = "#61e8ff";
const LINE: &str = "#29465e";
const LENGTH: f32 = 16.;
const COMMAND: &str = "agent-ui-inventory demo/example";

fn ease(t: f32, start: f32, seconds: f32) -> f32 {
    let a = ((t - start) / seconds).clamp(0., 1.);
    a * a * (3. - 2. * a)
}

// A pulse crosses the gap as each source line is added to the report.
fn row(t: f32, index: usize) -> Svgr<'static> {
    let record = &REPORT["interactions"][index];
    let element = record["component"].as_str().unwrap();
    let action = record["interaction"].as_str().unwrap();
    let attribute = record["attribute"].as_str().unwrap();
    let line = record["line"].as_u64().unwrap() as usize;
    let time = t - 3.4 - index as f32 * 1.8;
    let active = ease(time, 0., 0.3);
    let pulse = ease(time, 0.14, 0.76);
    let arrive = ease(time, 0.68, 0.4);
    let x = 660. + (120. * pulse).max(0.1);
    let y = 321 + index * 71;
    let source = include_str!("../example/Profile.tsx")
        .lines()
        .nth(line - 1)
        .unwrap()
        .trim();
    svgr!(<g transform={format!("translate(0 {y})")}>
        <rect x="95" y="-28" width="543" height="56" rx="8" fill="#133247" opacity={active} />
        <rect x="95" y="-23" width="3" height="46" rx="1" fill={CYAN} opacity={active}/>
        <text x="116" y="7" font-size="18" fill={MUTED}>{line.to_string()}</text>
        <text x="159" y="7" font-size="20" fill={PAPER}>{source.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")}</text>
        <path d="M660 0 H780" stroke={LINE} stroke-width="2" />
        <path d={format!("M660 0 H{x}")} stroke={CYAN} stroke-width="2" />
        <g opacity={active * (1.-arrive)}>
            <circle cx={x} cy="0" r="13" fill={CYAN} opacity="0.22" />
            <circle cx={x} cy="0" r="5" fill={CYAN} />
        </g>
        <rect x="780" y="-29" width="422" height="58" rx="10" fill="#0b1c2e" stroke={LINE} />
        <g opacity={arrive} transform={format!("translate({} 0)", 12.*(1.-arrive))}>
            <rect x="780" y="-29" width="422" height="58" rx="10" fill="#10293a" stroke="#3b687e" />
            <path d="M802 -1 l6 6 11 -12" stroke={GOLD} stroke-width="3" fill="none" stroke-linecap="round" />
            <text x="842" y="7" font-family={SANS} font-size="23" font-weight="bold" fill={PAPER}>{element}</text>
            <text x="964" y="7" font-size="21" fill={GOLD}>{action}</text>
            <text x="1179" y="7" font-size="19" text-anchor="end" fill={CYAN}>{attribute}</text>
        </g>
    </g>)
}

fn scan(t: f32) -> Svgr<'static> {
    let typed = (((t - 0.8) / 1.8).clamp(0., 1.) * COMMAND.len() as f32) as usize;
    let done = ease(t, 8.05, 0.38);
    let caption = if t < 3. {
        "Scan a TSX file"
    } else {
        "Find three interactions"
    };
    svgr!(<g>
        <text x="76" y="181" font-family={SANS} font-weight="bold" font-size="58" fill={PAPER}>{caption}</text>
        <rect x="78" y="219" width="582" height="326" rx="16" stroke={LINE} fill="#071525" />
        <path d="M78 273 H660" stroke={LINE}/>
        <g font-size="18" fill={MUTED}>
            <text x="106" y="253" fill={CYAN}>"&lt;/&gt;"</text>
            <text x="168" y="253" fill={PAPER}>"Profile.tsx"</text>
            <text x="842" y="253">"ELEMENT"</text>
            <text x="964" y="253">"ACTION"</text>
            <text x="1179" y="253" text-anchor="end">"ATTRIBUTE"</text>
        </g>
        {row(t,0)}
        {row(t,1)}
        {row(t,2)}
        <g opacity={done}>
            <text x="783" y="535" font-size="19" fill={GOLD}>"1 file   /   3 interactions"</text>
        </g>
        <text x="79" y="616" font-size="26" fill={GOLD}>"$"</text>
        <text x="113" y="616" font-size="26" fill={PAPER}>{&COMMAND[..typed]}</text>
        <rect x={115. + 15.65*typed as f32} y="594" width="12" height="26" fill={CYAN} opacity={1.-ease(t,2.7,0.2)}/>
    </g>)
}

fn report(t: f32) -> Svgr<'static> {
    let button = &REPORT["interactions"][1];
    let hit = ease(t, 10.7, 0.55);
    svgr!(<g>
        <g font-family={SANS}>
            <text x="76" y="230" font-weight="bold" font-size="58" fill={PAPER}>"Trace a click"</text>
            <text x="76" y="300" font-weight="bold" font-size="58" fill={PAPER}>"to its source"</text>
            <text x="79" y="369" font-size="25" fill={MUTED}>"The JSON report gives the file,"</text>
            <text x="79" y="407" font-size="25" fill={MUTED}>"line and column for each action."</text>
        </g>
        <rect x="78" y="466" width="419" height="78" rx="12" stroke={LINE} fill="#102539"/>
        <text x="106" y="514" font-size="24" fill={GOLD}>{format!("{}:{}:{}", button["file"].as_str().unwrap(),button["line"],button["column"])}</text>
        <path d="M 363 506 H 470 m -9 -9 l 9 9 -9 9" stroke={GOLD} stroke-width="2" fill="none"/>
        <rect x="555" y="135" width="647" height="471" rx="16" fill="#071525" stroke={LINE}/>
        <text x="588" y="181" font-size="19" fill={CYAN}>"interactions[1]"</text>
        <path d="M555 203 H1202" stroke={LINE}/>
        <rect x="585" y="286" width="585" height="98" rx="9" fill="#362d20" opacity={hit}/>
        <g font-size="22" fill={PAPER}>
            <text x="590" y="240">{"{"}</text>
            <text x="615" y="273">{format!("\"id\": {},",button["id"])}</text>
            <g fill={GOLD}>
                <text x="615" y="307">{format!("\"file\": {},",button["file"])}</text>
                <text x="615" y="340">{format!("\"line\": {},",button["line"])}</text>
                <text x="615" y="373">{format!("\"column\": {},",button["column"])}</text>
            </g>
            <text x="615" y="406">{format!("\"component\": {},",button["component"])}</text>
            <text x="615" y="439" fill={CYAN}>{format!("\"interaction\": {},",button["interaction"])}</text>
            <text x="615" y="472">{format!("\"attribute\": {},",button["attribute"])}</text>
            <text x="615" y="505">{format!("\"text\": {}",button["text"])}</text>
            <text x="590" y="538">{"}"}</text>
        </g>
    </g>)
}

#[derive(Debug)]
struct Inventory;
impl Video for Inventory {
    const FPS: usize = 30;
    const WIDTH: usize = 1280;
    const HEIGHT: usize = 720;

    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(LENGTH)
    }
    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let change = ease(t, 9.7, 0.55);
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 720"
            width={ctx.current_video_size.width} height={ctx.current_video_size.height}>
            <defs>
                <linearGradient id="navy" x2="1" y2="1">
                    <stop stop-color="#0b2238" />
                    <stop offset="1" stop-color="#020b17" />
                </linearGradient>
            </defs>
            <rect width="1280" height="720" fill="url(#navy)"/>
            <g font-family={MONO}>
                <path d="M79 69 V49 L96 39 113 49 V69 L96 79 Z" fill="#2c2924" stroke={GOLD} stroke-width="2"/>
                <path d="M88 59 l6 6 10 -12" stroke={GOLD} stroke-width="3" fill="none" stroke-linecap="round"/>
                <text x="134" y="66" font-size="20" font-weight="bold" fill={PAPER}>"AGENT UI INVENTORY"</text>
                <text x="1202" y="66" text-anchor="end" font-size="18" fill={CYAN}>{"TSX  /  JSX"}</text>
                <path d="M78 98 H1202 M78 655 H1202" stroke={LINE}/>
                <g transform={format!("translate(0 {})",-20.*change)} opacity={1.-change}>{scan(t)}</g>
                <g transform={format!("translate(0 {})",20.*(1.-change))} opacity={change}>{report(t)}</g>
                <rect x="78" y="654" width={(1124.*t/LENGTH).max(0.1)} height="2" fill={GOLD}/>
            </g>
        </svg>)
    }
}

fn main() -> ExitCode {
    cli::new(
        &Inventory,
        RenderOptions {
            load_system_fonts: true,
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[
                    ("crf", "17"),
                    ("preset", "fast"),
                    ("tune", "animation"),
                    ("threads", "2"),
                ]),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .default_output("inventory.mp4")
    .run()
}
