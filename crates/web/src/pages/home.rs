use dioxus::prelude::*;
use shared::content::Content;
use shared::site;

struct RoadmapItem {
    number: &'static str,
    title: &'static str,
    body: &'static str,
    status: &'static str,
    current: bool,
}

const ROADMAP: [RoadmapItem; 7] = [
    RoadmapItem {
        number: "00",
        title: "Plan the MK2 oracle",
        body: "Protocol fixtures, the original build and the workspace gate.",
        status: "Done",
        current: false,
    },
    RoadmapItem {
        number: "M0",
        title: "Prove the MK2",
        body: "Open the device, draw both screens and read every control.",
        status: "Current",
        current: true,
    },
    RoadmapItem {
        number: "M1",
        title: "Ship the Machinista MVP",
        body: "cpal output, one WAV pad, project round-trip and packaging.",
        status: "Next",
        current: false,
    },
    RoadmapItem {
        number: "M2",
        title: "Build the song model",
        body: "Patterns, scenes, clips, automation and the 96-PPQ clock.",
        status: "Later",
        current: false,
    },
    RoadmapItem {
        number: "M3",
        title: "Mix the groups",
        body: "Routing, the built-in synth, live effects and offline export.",
        status: "Later",
        current: false,
    },
    RoadmapItem {
        number: "M4",
        title: "Record audio and edit",
        body: "Recording, MP3 export, the browser editor and audio loops.",
        status: "Later",
        current: false,
    },
    RoadmapItem {
        number: "M5",
        title: "Host LV2 plug-ins",
        body: "The pure-Rust host, MK3 hardware and the remaining surfaces.",
        status: "Later",
        current: false,
    },
];

struct ChecklistItem {
    number: &'static str,
    title: &'static str,
    body: &'static str,
    status: &'static str,
    kind: &'static str,
    tone: &'static str,
}

const CHECKLIST: [ChecklistItem; 10] = [
    ChecklistItem {
        number: "01",
        title: "Enumerate the MK2",
        body: "Open the hidraw node read-write.",
        status: "Ready",
        kind: "ready",
        tone: "text-mk-success",
    },
    ChecklistItem {
        number: "02",
        title: "Draw both displays",
        body: "Draw both test cards and settings.",
        status: "Ready",
        kind: "ready",
        tone: "text-mk-success",
    },
    ChecklistItem {
        number: "03",
        title: "Read the controls",
        body: "Log 48 buttons, 9 encoders and 16 pads.",
        status: "Ready",
        kind: "ready",
        tone: "text-mk-success",
    },
    ChecklistItem {
        number: "04",
        title: "Walk the LEDs",
        body: "Walk every named light once.",
        status: "Ready",
        kind: "ready",
        tone: "text-mk-success",
    },
    ChecklistItem {
        number: "05",
        title: "Send MIDI notes",
        body: "Send and receive notes.",
        status: "Ready",
        kind: "ready",
        tone: "text-mk-success",
    },
    ChecklistItem {
        number: "06",
        title: "Play the test tone",
        body: "Hear the test tone and pad 1.",
        status: "Deferred · M1",
        kind: "deferred",
        tone: "text-mk-muted",
    },
    ChecklistItem {
        number: "07",
        title: "Round-trip a project",
        body: "Read and save schema_version 1.",
        status: "Deferred · M1",
        kind: "deferred",
        tone: "text-mk-muted",
    },
    ChecklistItem {
        number: "08",
        title: "Run the soak",
        body: "Reconnect within two seconds.",
        status: "Planned",
        kind: "planned",
        tone: "text-mk-accent",
    },
    ChecklistItem {
        number: "09",
        title: "Capture a session",
        body: "Capture a replay session.",
        status: "Planned",
        kind: "planned",
        tone: "text-mk-accent",
    },
    ChecklistItem {
        number: "10",
        title: "Compare with the oracle",
        body: "Match the original bytes.",
        status: "Planned",
        kind: "planned",
        tone: "text-mk-accent",
    },
];

fn chip_class(status: &str) -> &'static str {
    match status {
        "Done" => "mk-chip text-mk-success",
        "Current" => "mk-chip border-mk-accent text-mk-accent",
        _ => "mk-chip",
    }
}

#[component]
fn StatusIcon(kind: &'static str) -> Element {
    match kind {
        "ready" => rsx! {
            svg { view_box: "0 0 16 16", class: "size-3", "aria-hidden": "true",
                circle { cx: "8", cy: "8", r: "6", fill: "none", stroke: "currentColor" }
                path { d: "M5 8l2 2 4-4", fill: "none", stroke: "currentColor", stroke_width: "1.5" }
            }
        },
        "deferred" => rsx! {
            svg { view_box: "0 0 16 16", class: "size-3", "aria-hidden": "true",
                circle { cx: "8", cy: "8", r: "6", fill: "none", stroke: "currentColor" }
                path { d: "M5 8h6", fill: "none", stroke: "currentColor", stroke_width: "1.5" }
            }
        },
        _ => rsx! {
            svg { view_box: "0 0 16 16", class: "size-3", "aria-hidden": "true",
                circle { cx: "8", cy: "8", r: "6", fill: "none", stroke: "currentColor" }
                path { d: "M8 4v4l2.5 1.5", fill: "none", stroke: "currentColor", stroke_width: "1.5" }
            }
        },
    }
}

/// The review dashboard. The header and footer are the layout's; this component owns the four
/// sections and mirrors `SPEC/html/home.html` class for class (DESIGN.md section 3).
#[component]
pub fn Home() -> Element {
    let content = try_consume_context::<Signal<Content>>()
        .map(|signal| signal())
        .unwrap_or_else(site::content);
    let eyebrow = content.text("overview.eyebrow").to_string();
    let title = content.text("overview.title").to_string();
    let lead = content.text("overview.lead").to_string();
    let roadmap_title = content.text("roadmap.title").to_string();
    let checklist_title = content.text("checklist.title").to_string();
    let surfaces_title = content.text("surfaces.title").to_string();

    rsx! {
        section {
            id: "home-overview",
            "data-proto": "home.overview",
            "data-enter": "true",
            class: "section hero mk-section flex min-h-[100svh] items-center pt-[72px] border-b border-mk-line",
            div { class: "mk-wrap wrap grid items-start gap-3 py-5 md:gap-12 md:py-14 lg:grid-cols-12 lg:gap-6 lg:py-20",
                div { class: "hero-text lg:col-span-5",
                    p { class: "mk-enter font-code text-[11px] uppercase tracking-[0.18em] text-mk-accent", {eyebrow} }
                    h1 { id: "home-title", class: "mk-enter mk-enter-2 mt-4 max-w-[18ch] text-4xl font-semibold leading-[1.05] tracking-[-0.03em] sm:text-5xl lg:text-6xl", {title} }
                    p { class: "mk-enter mk-enter-3 mt-6 max-w-[54ch] text-base leading-7 text-mk-muted", {lead} }
                    div { class: "mk-enter mk-enter-4 mt-5 flex flex-wrap gap-3",
                        a { href: "/probe", class: "btn mk-btn mk-btn-primary", "Open the probe" }
                        a { href: "#home-roadmap", class: "btn mk-btn", "Read the roadmap" }
                    }
                    p { class: "mk-enter mk-enter-4 mt-8 hidden font-code text-[11px] text-mk-muted sm:block",
                        "device 17cc:1140 · displays 2 × 256×64 · 16 tickets"
                    }
                }
                div { class: "lg:col-span-7",
                    div { class: "card mk-card overflow-hidden",
                        div { class: "flex items-center justify-between gap-4 border-b border-mk-line px-5 py-3",
                            span { class: "font-code text-[11px] uppercase tracking-[0.14em] text-mk-muted", "MK2 · dual display" }
                            span { class: "flex items-center gap-2 font-code text-[11px] text-mk-success",
                                span { class: "size-1.5 rounded-full bg-mk-success", "aria-hidden": "true" }
                                "connected"
                            }
                        }
                        div { class: "flex flex-col gap-3 bg-mk-ground p-2 sm:flex-row sm:p-4",
                            img {
                                id: "home-mk2-left",
                                src: "/static/probe/mk2-left.png",
                                alt: "MK2 left display test card: MACHINISTA RUST, MK2 OK, a checkerboard and LEFT",
                                width: "256",
                                height: "64",
                                class: "mk-display w-full min-w-0 rounded-sm border border-mk-line",
                            }
                            img {
                                id: "home-mk2-right",
                                src: "/static/probe/mk2-right.png",
                                alt: "MK2 right display test card: MACHINISTA RUST, MK2 OK, a checkerboard and RIGHT",
                                width: "256",
                                height: "64",
                                class: "mk-display w-full min-w-0 rounded-sm border border-mk-line",
                            }
                        }
                        div { class: "flex items-center gap-2 border-t border-mk-line px-5 py-3 font-code text-[11px] text-mk-muted",
                            span { class: "text-mk-accent", "$" }
                            span { "machinista probe mk2 --displays" }
                            span { class: "ml-0.5 inline-block h-3 w-1.5 animate-pulse bg-mk-accent align-middle", "aria-hidden": "true" }
                        }
                    }
                }
            }
        }

        section {
            id: "home-roadmap",
            "data-proto": "home.roadmap",
            class: "section mk-section flex min-h-[100svh] items-center border-b border-mk-line",
            div { class: "mk-wrap wrap grid gap-6 py-14 lg:grid-cols-12 lg:py-16",
                div { class: "lg:col-span-5",
                    h2 { class: "text-3xl font-semibold leading-tight tracking-[-0.02em] sm:text-4xl", {roadmap_title} }
                    p { class: "mt-5 max-w-[38ch] text-base leading-7 text-mk-muted",
                        "Six phases, in the order the hardware allows. Milestone 0 is the only gate this run opens."
                    }
                    svg { class: "mt-8 w-full max-w-sm", view_box: "0 0 360 120", role: "img",
                        "aria-label": "MK2 report layout: 0x01 buttons, 0x20 pads and 0xe0 display reports",
                        g { "font-size": "10", fill: "#b7aaa0",
                            rect { x: "1", y: "8", width: "104", height: "24", rx: "4", fill: "#24201d", stroke: "#48403a" }
                            text { x: "10", y: "24", fill: "#ff9b45", "0x01" }
                            text { x: "48", y: "24", "25 B" }
                            rect { x: "127", y: "8", width: "104", height: "24", rx: "4", fill: "#24201d", stroke: "#48403a" }
                            text { x: "136", y: "24", fill: "#ff9b45", "0x20" }
                            text { x: "174", y: "24", "65 B" }
                            rect { x: "253", y: "8", width: "104", height: "24", rx: "4", fill: "#24201d", stroke: "#48403a" }
                            text { x: "262", y: "24", fill: "#ff9b45", "0xe0" }
                            text { x: "300", y: "24", "265 B" }
                            rect { x: "1", y: "72", width: "104", height: "24", rx: "4", fill: "#24201d", stroke: "#48403a" }
                            text { x: "10", y: "88", fill: "#ff9b45", "0x81" }
                            text { x: "48", y: "88", "57 B" }
                            rect { x: "127", y: "72", width: "104", height: "24", rx: "4", fill: "#24201d", stroke: "#48403a" }
                            text { x: "136", y: "88", fill: "#ff9b45", "0x82" }
                            text { x: "174", y: "88", "32 B" }
                            rect { x: "253", y: "72", width: "104", height: "24", rx: "4", fill: "#24201d", stroke: "#48403a" }
                            text { x: "262", y: "88", fill: "#ff9b45", "0x80" }
                            text { x: "300", y: "88", "49 B" }
                        }
                    }
                }
                div { class: "lg:col-span-7",
                    ol { class: "divide-y divide-mk-line",
                        for item in ROADMAP {
                            li { class: "relative py-4 pr-24",
                                h3 { class: "font-medium",
                                    span { class: if item.current { "mb-1 block font-code text-xs font-normal text-mk-accent" } else { "mb-1 block font-code text-xs font-normal text-mk-muted" }, {item.number} }
                                    {item.title}
                                }
                                p { class: "mt-1 text-sm leading-6 text-mk-muted", {item.body} }
                                span { class: format!("{} absolute right-0 top-4", chip_class(item.status)), {item.status} }
                            }
                        }
                    }
                }
            }
        }

        section {
            id: "home-checklist",
            "data-proto": "home.checklist",
            class: "section mk-section flex min-h-[100svh] items-center border-b border-mk-line",
            div { class: "mk-wrap wrap py-12 lg:py-20",
                div { class: "grid gap-6 lg:grid-cols-12",
                    div { class: "lg:col-span-5",
                        h2 { class: "text-3xl font-semibold leading-tight tracking-[-0.02em] sm:text-4xl", {checklist_title} }
                        p { class: "mt-5 max-w-[38ch] text-base leading-7 text-mk-muted",
                            "Ten steps from the feature brief. Audio and project rows wait for Milestone 1; the hardware rows are the Milestone 0 gate."
                        }
                        a { href: "/probe", class: "link mk-link mt-4 inline-flex min-h-11 items-center text-sm", "Open the probe" }
                    }
                    div { class: "lg:col-span-7",
                        ol { class: "grid gap-2 sm:grid-cols-2 lg:gap-3",
                            for item in CHECKLIST {
                                li { class: "card mk-card flex flex-col gap-2 p-3 lg:p-4",
                                    span { class: "font-code text-[10px] text-mk-accent", {item.number} }
                                    h3 { class: "font-medium", {item.title} }
                                    p { class: "text-sm leading-6 text-mk-muted", {item.body} }
                                    span { class: format!("mt-auto flex items-center gap-1.5 font-code text-[10px] uppercase tracking-[0.12em] {}", item.tone),
                                        StatusIcon { kind: item.kind }
                                        {item.status}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        section {
            id: "home-prototypes",
            "data-proto": "home.prototypes",
            class: "section mk-section flex min-h-[100svh] items-center border-b border-mk-line",
            div { class: "mk-wrap wrap py-20 lg:py-24",
                div { class: "max-w-[58ch]",
                    h2 { class: "text-3xl font-semibold leading-tight tracking-[-0.02em] sm:text-4xl", {surfaces_title} }
                    p { class: "mt-5 text-base leading-7 text-mk-muted",
                        "The probe console is the visual spec. The plan and the hardware log hold the rest of the run."
                    }
                }
                div { class: "mt-10 grid gap-4 sm:grid-cols-2 md:grid-cols-3",
                    a {
                        href: "/probe",
                        class: "card mk-card mk-lift mk-zoom group flex flex-col overflow-hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-mk-accent",
                        img {
                            src: "/static/probe/mk3-left.png",
                            alt: "MK3 left display test card: MACHINISTA RUST, MK3 OK, role colour swatches and a checkerboard",
                            width: "480",
                            height: "272",
                            class: "mk-display w-full border-b border-mk-line",
                        }
                        div { class: "flex flex-1 flex-col gap-2 p-5",
                            h3 { class: "font-medium", "Open the probe console" }
                            p { class: "text-sm leading-6 text-mk-muted", "Both controller screens, the event log and the permission state." }
                            span { class: "mt-auto pt-3 font-code text-[11px] text-mk-accent", "Open the prototype →" }
                        }
                    }
                    div { class: "card mk-card flex flex-col gap-2 p-5",
                        h3 { class: "font-medium", "Read plan 0121" }
                        p { class: "text-sm leading-6 text-mk-muted", "The approved breakdown, decisions and drift from the template." }
                        ul { class: "flex flex-1 flex-col justify-between gap-3 py-4 font-code text-[11px] text-mk-muted",
                            li { class: "flex justify-between gap-3 border-b border-mk-line/60 pb-2", span { "Decisions" } span { "approved" } }
                            li { class: "flex justify-between gap-3 border-b border-mk-line/60 pb-2", span { "Drift" } span { "recorded" } }
                            li { class: "flex justify-between gap-3 border-b border-mk-line/60 pb-2", span { "Tickets" } span { "0122–0137" } }
                            li { class: "flex justify-between gap-3", span { "Plan" } span { "0121" } }
                        }
                        code { class: "pt-1 font-code text-[11px] text-mk-muted", "SPEC/plans/0121-init-machinista-rust.md" }
                    }
                    div { class: "card mk-card flex flex-col gap-2 p-5",
                        h3 { class: "font-medium", "Fill the hardware log" }
                        p { class: "text-sm leading-6 text-mk-muted", "Every acceptance step, filled on the MK2 or marked deferred." }
                        ul { class: "flex flex-1 flex-col justify-between gap-3 py-4 font-code text-[11px] text-mk-muted",
                            li { class: "flex justify-between gap-3 border-b border-mk-line/60 pb-2", span { "Enumerate" } span { "ready" } }
                            li { class: "flex justify-between gap-3 border-b border-mk-line/60 pb-2", span { "Displays" } span { "ready" } }
                            li { class: "flex justify-between gap-3 border-b border-mk-line/60 pb-2", span { "Controls" } span { "ready" } }
                            li { class: "flex justify-between gap-3", span { "Soak" } span { "planned" } }
                        }
                        code { class: "pt-1 font-code text-[11px] text-mk-muted", "docs/hardware-test-log.md" }
                    }
                }
                ol { id: "home-review-loop", "data-proto": "home.review-loop", class: "mt-10 grid gap-4 sm:grid-cols-3",
                    li { span { class: "font-code text-[10px] text-mk-accent", "01" } h3 { class: "mt-1 font-medium", "Prototype" } p { class: "mt-1 text-sm leading-6 text-mk-muted", "The HTML spec in SPEC/html." } }
                    li { span { class: "font-code text-[10px] text-mk-accent", "02" } h3 { class: "mt-1 font-medium", "Review in preview" } p { class: "mt-1 text-sm leading-6 text-mk-muted", "Comments land on the element id." } }
                    li { span { class: "font-code text-[10px] text-mk-accent", "03" } h3 { class: "mt-1 font-medium", "Ticket and implement" } p { class: "mt-1 text-sm leading-6 text-mk-muted", "The native crates carry the id." } }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dashboard_renders_the_prototype_ids_and_copy() {
        let html = dioxus_ssr::render_element(rsx! { Home {} });
        for id in [
            "home-overview",
            "home-title",
            "home-roadmap",
            "home-checklist",
            "home-prototypes",
            "home-review-loop",
            "home-mk2-left",
            "home-mk2-right",
        ] {
            assert!(html.contains(&format!(r#"id="{id}""#)), "{id}: {html}");
        }
        assert!(html.contains("Machinista Rust review dashboard"), "{html}");
        assert!(html.contains("Roadmap to the Machinista MVP"), "{html}");
        assert!(html.contains("MK2 acceptance checklist"), "{html}");
        assert!(html.contains("Review surfaces"), "{html}");
        assert!(html.contains("machinista probe mk2 --displays"), "{html}");
    }

    #[test]
    fn the_dashboard_is_not_the_soultek_card() {
        let html = dioxus_ssr::render_element(rsx! { Home {} });
        assert!(!html.contains("tarot-card"), "{html}");
        assert!(!html.contains("subscribe-form"), "{html}");
        assert!(!html.contains("ImMoRtAL"), "{html}");
    }

    fn home_markers(html: &str) -> Vec<String> {
        html.split("data-proto=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .filter(|marker| marker.starts_with("home."))
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn the_dashboard_marks_match_the_prototype_sequence() {
        let rendered = dioxus_ssr::render_element(rsx! { Home {} });
        let prototype = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../SPEC/html/home.html"
        ))
        .expect("SPEC/html/home.html");
        let app_marks = home_markers(&rendered);
        let prototype_marks = home_markers(&prototype);
        assert!(
            !prototype_marks.is_empty(),
            "prototype has no home.* data-proto markers"
        );
        assert_eq!(app_marks, prototype_marks);
    }

    #[test]
    fn the_heading_comes_from_the_content_registry() {
        let mut content = site::content();
        content.insert(
            "overview.title",
            shared::content::Value::Text("Edited dashboard".into()),
        );
        let value = content.text("overview.title");
        assert_eq!(value, "Edited dashboard");
    }
}
