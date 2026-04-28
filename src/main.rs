// =============================================================================
//  main.rs  — UI
//  Jangan edit file ini kecuali kamu mau ubah tampilannya.
//  Cukup edit src/technical_test.rs untuk menjawab soal!
// =============================================================================

use leptos::prelude::*;

mod technical_test;
use technical_test::ExerciseResult;

// ---------------------------------------------------------------------------
//  LocalStorage helpers
// ---------------------------------------------------------------------------
const STORAGE_KEY: &str = "leptos_technical_test_v1";

fn save_results(results: &[bool]) {
    let Ok(json) = serde_json::to_string(results) else { return };
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(STORAGE_KEY, &json);
        }
    }
}

fn load_results() -> Option<Vec<bool>> {
    let window  = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    let json    = storage.get_item(STORAGE_KEY).ok()??;
    serde_json::from_str(&json).ok()
}

// ---------------------------------------------------------------------------
//  Root component
// ---------------------------------------------------------------------------
#[component]
pub fn App() -> impl IntoView {
    let exercises: Vec<ExerciseResult> = technical_test::run_tests();

    // Ambil data history dari LocalStorage
    let history = load_results().unwrap_or_else(|| vec![false; exercises.len()]);
    let mut current_results = vec![false; exercises.len()];

    let cells: Vec<_> = exercises
        .into_iter()
        .enumerate()
        .map(|(i, ex)| {
            let passed = ex.passed;
            let ever_passed = history.get(i).copied().unwrap_or(false);
            current_results[i] = passed || ever_passed;

            let (bg_color, show_num, is_fail) = if passed {
                ("bg-green-500", false, false)
            } else if ever_passed {
                ("bg-red-500", false, true)
            } else {
                ("bg-stone-950", true, false)
            };

            let num = ex.number;

            view! {
                <div
                    class=format!("{} aspect-square flex items-center justify-center transition-all duration-200 shadow-md", bg_color)
                >
                    {if passed {
                        view! {
                            <svg xmlns="http://www.w3.org/2000/svg" width="52" height="52" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="text-white">
                                <path d="M20 6 9 17l-5-5"/>
                            </svg>
                        }.into_any()
                    } else if is_fail {
                        view! {
                            <svg xmlns="http://www.w3.org/2000/svg" width="52" height="52" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="text-white">
                                <path d="M18 6 6 18"/><path d="m6 6 12 12"/>
                            </svg>
                        }.into_any()
                    } else {
                        view! {
                            <span class="text-4xl font-bold text-white leading-none">{num}</span>
                        }.into_any()
                    }}
                </div>
            }
        })        .collect();

    save_results(&current_results);

    view! {
        <div class="w-full px-6 ml-0">
            <h1 class="text-6xl text-center mb-[-6px]">"🦀"</h1>
            <h1 class="text-[28px] font-bold mb-[-4px] text-center tracking-tight text-[#1c1b1f]">
                "Technical Test"
            </h1>
            <p class="text-center text-slate-400 italic mb-6">
                "Push your limit!"
            </p>

            <div class="grid grid-cols-[repeat(auto-fit,minmax(100px,1fr))] gap-3">
                {cells}
            </div>
        </div>
    }
    }
// ---------------------------------------------------------------------------
fn main() {
    leptos::mount::mount_to_body(App);
}
