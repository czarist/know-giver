# Roadmap — Know Giver

## In progress — Replace local transcription with Nemotron 3.5 0.6B

Decision (2026-11-15): replace the current local STT pipeline with
`nvidia/nemotron-3.5-asr-streaming-0.6b` to address inaccurate transcription and
language confusion. Shipped in 0.42.0 (2026-11-24). Decision (2026-11-23): Nemotron is the default from 8 GB of memory
(the minimum); below that, Parakeet stays the default. Recommended: 16 GB and a
dedicated card with 4 GB (`crates/audio/src/hardware.rs`, read from the registry,
`/sys` or `sysctl`). Dedicated cards with 2 GB or more pick the build: CUDA on NVIDIA,
Vulkan on AMD and Intel (CPU build as fallback); without one, the CPU build. Settings shows the recommendation; a recognizer the student
picks there is kept (`stt_engine_chosen`). First results (2026-11-23, [docs/nemotron-evaluation.md](docs/nemotron-evaluation.md)):
about half of Parakeet's word errors (13% against 26%), and "Sim / Não / Isso" no
longer come out in English.

- [x] Integrate Nemotron through a suitable local runtime: the official
      [NeMo-Speech.cpp](https://github.com/NVIDIA/NeMo-Speech.cpp) v0.3.0 builds run
      `nemo-speech serve` as a child process on 127.0.0.1 with the official q8_0 GGUF
      (742 MB); `crates/audio/src/nemotron.rs` starts it (`--no-warmup`: the server's
      own warmup aborts the v0.3.0 Vulkan build with `GGML_ASSERT(ne1 == ne11)`), warms
      it up with one second of faint noise, and posts each turn as a 16 kHz PCM16 WAV
      to `/v1/audio/transcriptions`. sherpa-onnx also gained this model with a
      `language` option (PR #3671), but upgrading it would touch the Kokoro runtime.
      Run on the owner's PC and in a real lesson on 2026-11-23.
- [x] Pick CPU or GPU per computer:
      - builds: CUDA (NVIDIA, Windows and Linux x86_64, about 500 MB with CUDA 13,
        downloaded only when an NVIDIA driver is installed — `nvcuda.dll`,
        `/proc/driver/nvidia` — and counted in the size shown before downloading),
        Vulkan (Windows, Linux; AMD and Intel GPUs) or Metal (Apple silicon), and CPU.
        Intel Macs have no official GPU build;
      - a GPU build is used only when `nemo-speech doctor --json` lists a GPU that is
        not a software renderer (llvmpipe, SwiftShader, Microsoft Basic Render), has
        1.5 GB free and a compatible driver (`driver_runtime_compatible`);
      - right after installing (or on first use, for earlier installs) every usable
        build is started and timed on four seconds of audio, best of two; the fastest
        is saved in `models/nemo-speech/fastest.txt` and tried first, the others stay
        as fallbacks. A GPU build must be 20% faster than the CPU build to win.
        Reinstalling the runtime, or deleting the file, times them again;
      - a GPU build that crashes while loading leaves `know-giver-gpu-failed.txt` beside
        it and is skipped until it is reinstalled;
      - timing and server starts share one lock, so parallel downloads or a lesson
        preload never stop each other's servers;
      - `KG_NEMOTRON_BACKEND=cpu|gpu|cuda` forces one build for measurements.
- [ ] Target entry-level Intel/AMD CPUs with 8 GB total system RAM and no dedicated
      GPU, including shared-memory pressure on integrated GPUs. Measured so far:
      - RTX 3060 + Ryzen 7 5700X (Windows): CUDA gives the CPU build's transcripts at
        about 10x its speed (25 ms per phrase); picked by the timing;
      - RX 5500 + i7-4770 (Linux, RADV): Vulkan is 1.6x faster than the CPU on real
        clips but, as on NVIDIA, drops one-word answers ("Sim" empty) and never adds
        punctuation; the timing keeps the CPU there;
      - CPU build: about 0.8 GB peak RAM. Still to measure on an 8 GB machine without
        a GPU, on an Intel GPU and on macOS.
      Revisit Vulkan when a NeMo-Speech release fixes its output (the 2026-11-13
      nightly has no Vulkan changes). ROCm/HIP and SYCL have no official build; not
      worth building ourselves for this model's size.
- [ ] Explicitly select the student's spoken language (pt-BR first), rather than
      relying on automatic detection. Done in code: every request sends
      `language=pt-BR` (from `local-ai.toml`), and Nemotron gets no Whisper second
      opinion. Checked by `nemotron_end_to_end` (engine, `#[ignore]`): final transcript,
      short answer, live caption, silence, three turns at once, a server killed between
      turns, and removing the runtime while its server runs. Still to check: whether
      live captions (one full request per partial) keep up on an entry-level CPU.
- [ ] Compare the current pipeline and Nemotron on identical recordings: Brazilian
      accents, exam terminology, numbers, noise, pauses and short answers. Done with
      the 17 phrases in four Piper voices plus a noisy set, on two machines (table in
      [docs/nemotron-evaluation.md](docs/nemotron-evaluation.md)). Still needed: real
      voices through a real microphone, the owner's recordings, and release thresholds
      from those measurements. Tooling: `nemotron_check` takes WAV files or folders and
      prints WER against a `.txt` beside each WAV, time per clip, real-time factor, peak
      memory and the fastest build here.
- [x] Validate supported spoken languages and document gaps across all five app
      locales; STT support alone does not enable unavailable TTS voices. From the model
      card: pt-BR, en-US and ja-JP are transcription-ready, zh-CN (Mandarin) has broad
      coverage, and there is no zh-TW locale. Voice lessons stay Portuguese, so the app
      sends `pt-BR`.
- [ ] Pin the selected runtime/model versions and checksums in `local-ai.toml`
      (done: NeMo-Speech.cpp v0.3.0 `20999cc`, Apache-2.0, per-platform CPU, Vulkan or
      Metal and CUDA archives with sizes; model revision `ea30d66`, OpenMDW-1.1;
      credited in the READMEs). Downloads tested: Windows from scratch (CPU, Vulkan,
      CUDA); Linux x86_64 CPU and Vulkan archives checked and run by hand. macOS and
      the app's own download on Linux are untested. Parakeet stays installed as the
      fallback and as the default on computers under 8 GB.
- [x] Default per computer (2026-11-23): Nemotron from 8 GB of memory, Parakeet below.
      A dedicated card (2 GB or more: NVIDIA; AMD not named "… Graphics"; Intel Arc
      A/B) runs it on the GPU. Known cost: on AMD and Intel the v0.3.0 Vulkan build
      drops some one-word answers and adds no punctuation; revisit with the next
      NeMo-Speech release. Still to check on real machines: an AMD APU and an Intel
      Arc card are classified right.

Model reference: <https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b>.

## Current Status

Version 0.48.1. Everything an agent can build and check without a human ear, a
microphone or other platforms is done. What remains open needs a person, hardware or
the real AI service (listed under "Not yet verified"). Each release ends with a
CHANGELOG entry, the workspace version bump and an annotated tag `vX.Y.Z` on `main`.
Work happens on short-lived task branches from `dev`, merged into `dev`; the owner merges
`dev` into `main` on GitHub (see "Git workflow" in CLAUDE.md). Up to v0.31.2, releases
were committed to `main` directly.

The system tray, optional login startup and study reminders are implemented on `dev`.
The app keeps running when its window is closed, and only one copy runs: opening it again
shows the running window. Reminders are Know Giver's own popup, every 3 hours by default
(30 minutes to 8 hours in Settings), while the student is away from the app and the
active plan has an unfinished subject. Native tray, popup and installer behavior still
needs testing on Windows, macOS and Linux.

In 0.48.1: the update check falls back to the release page when GitHub's API limit is
reached (shared internet addresses), so the update bar still appears.

In 0.48.0: code is shown as formatted code in the lesson chat, quizzes and reviews and is
never read aloud; the topic's handout opens beside a review.

In 0.47.6: the study plan can group topics by week, subject or difficulty.

In 0.47.5: the lesson's device picker works inside its popup (plain lists), a calmer
chat box (two lines, Enter sends), a neutral emoji button and line-style emoji in the
text field, a "+" for reactions, and long handout titles that wrap before their buttons.

In 0.47.4: microphone and output switched during a lesson; a richer board kept for
the whole lesson (code with syntax colors, pages to look back); English terms respelled
for the main voice; colored emoji, reactions to the tutor's turns and the tutor reading
the student's mood; student preference notes the tutor keeps and reads. Not yet tried by
a person: switching devices on real hardware, the respelled pronunciation and how well
the model follows the new board and note lines.

In 0.46.0: moving to another computer through one `.kgbackup` file (plans,
progress, handouts, written answers and preferences; never the AI, its key or account
sessions), exported and imported in Settings or from the first screen of the setup, which
then opens on the AI step.

In 0.45.1: interface sounds (a different one for each kind of button, chimes for answers,
a fanfare for finished work and won challenges), celebrations (confetti, pulse, shake),
both with switches in Settings; a pause and play for the tutor's voice in lessons; and a
longer wait before the tutor answers (1.6 s, +1.5 s for an unfinished sentence).

In 0.44.0: Korean (UI, prompts, README) and South Korea as a public region, with its own
terms, privacy policy and exam culture; Korean lessons are typed until a Korean voice
exists.

In 0.43.1: an `OPENAI_API_KEY` from `.env` or the system applies only to its
own server (it was sent to Z.ai after a provider switch and refused), Settings keeps Save
in a fixed bottom bar, and a refused key shows the server's message and code.

Know Giver credits its maker, Trentin Software (https://trentin.software): a faint
watermark and a footer link on handout PDFs, a faint mark on the lesson whiteboard, and a
link in the sidebar and in Settings → About.

### Handoff for the next agent

**Before building:** the owner's PC powers off under long full-CPU builds (five
unexpected shutdowns on 2026-10-29, no bug check and no hardware errors logged: a power or
thermal cut). Build and test with `-j 2` to `-j 4` and matching `--test-threads`; a
power loss mid-build corrupted `target/debug` and the git index once. The Windows release
app and CPU/Vulkan OCR runtimes were rebuilt and the portable package was verified on
2026-11-03. Do not start another full release build unless needed.

**Next up, in order:**
000. English prompts (v0.30.0): run `KG_PROMPT_LANG=en cargo run -p kg-ai --example
   live_check` and a lesson with the app in English; check the tutor keeps the markers
   (`QUADRO:`, `ETAPA:`, `FIM`) and that handouts and quizzes come out in English.
00. Written answers (v0.29.0): run [docs/validation-discursive.md](docs/validation-discursive.md)
   with the owner's vision model and real handwritten pages: legible, crossed-out,
   several pages and bad photos. Check the transcript keeps the student's errors, that
   the photo thresholds (`BLUR_EDGE`, dark, contrast in `kg_engine::discursive::images`)
   suit real phone photos, and how the grade compares with a human correction.
0. Lessons (v0.27.0): run a Normal and a Full lesson on a prepared topic with the
   real model. The tutor now gets each step's key points and the quiz's questions; check
   it covers them before `ETAPA:`, that replies stay short, and how long lessons take.
1. Student turns (v0.26.2): the log of 2026-10-28 showed every turn ending after
   about 450 ms of quiet (`quiet_ms=453`), because Parakeet ends almost every partial
   with a full stop. The wait is now a setting (`turn_pause`, 1 s default, +0.8 s
   without a finished sentence; 1.6 s and +1.5 s since v0.45.1, up to 5 s), speech counts from level 0.0025, and any English
   word without a Portuguese one asks Whisper. The owner's recording was exactly 0.0
   between words and about 0.005 during speech: a driver noise suppressor and a low
   microphone gain. Check new logs (`end of turn ... quiet_ms`) before tuning more.
2. Voices (v0.28.0): Kokoro now stays loaded in the app through
   `sherpa-onnx-c-api.dll` (module `kg_audio::kokoro_ffi`, the only `unsafe` code;
   the workspace lint is `deny`), 1.2–2.3 s per sentence. English passages marked
   `[en]…[/en]` by the tutor are read by an English Kokoro voice, still as a separate
   program (Kokoro's language is set when the model loads; a second loaded copy would
   double the memory). Check with the owner: memory use with Kokoro loaded, how the
   English voice sounds, and whether the tutor marks English well.
   Mistakes notebook, lesson drafts and recaps, spoken reviews (v0.28.0): check with
   real use that a resumed lesson picks up naturally and that reviews read aloud.
3. Check v0.26.0 with the real model and a person: does the tutor write `ROTEIRO:`
   in its first answer, mark `ETAPA: n` at sensible moments and close with `FIM` after
   the final review? Does the handout writer pick useful `image` titles? Read a
   whole-plan handout (100+ pages) in the reader and watch memory and scrolling.
4. Microphone (v0.25.0): one stream open for the whole lesson, speech threshold 0.005,
   recordings made louder and their pauses shortened before STT, English-looking Parakeet output sent to
   Whisper (short window, token budget). Ask the user for `know-giver.log` (data
   folder) and `last-recording.wav` before tuning further.
5. Conversation flow (v0.20.0–v0.22.0): Parakeet with live captions, end of turn when
   the caption is stable (0.45 s after a sentence, 1.2 s otherwise), a spoken "Hum."
   while the answer is written, continuation while the tutor thinks, barge-in with echo
   recognized by comparing words, Piper kept running. Measured before: silence 1.4 s,
   Whisper small 4.7 s, first tutor sentence 1.5–2.2 s (server time; reusing the
   connection did not help; glm-4.5-flash/air are not faster), first Piper chunk
   ~0.6 s. The app logs "end of turn" and "first tutor sentence" timings: ask the user
   for those lines before tuning further. Still to check with a real
   microphone and speakers: false interruptions from echo (raise the word threshold if
   they happen), CPU load of checks while the tutor speaks, and how often one-word
   answers need the Whisper check.
6. Human checks (cannot be done by an agent): listening comparison Piper × Kokoro and
   choice of Piper expressiveness/rhythm defaults; live microphone loop with streamed
   speech; installer build and install test; tray, login startup and reminder popup
   behavior on Windows, macOS and Linux.
7. Tutor fact-checking: live lesson answers are not reviewed. A streamed reply on crase
   claimed "meio-dia"/"meia-noite" take no crase, which is wrong. Options: a lighter
   review of each finished reply shown as a correction, or stronger prompting.
8. Try a different model family as `MODEL_VERIFIER` (for example a local Ollama model)
   and compare the drop rate with `handout_check`.

Planned, not started: managed local AI (Phase 8) — hardware diagnosis, model install,
LiteLLM as a local proxy and optional gpu-unlock. Start with its investigation (8.1).
Then proxy mode (Phase 9): several keys and models, including free plans, in a fallback
order through the same LiteLLM proxy. The bundled CPU/Vulkan (and downloaded CUDA) `llama-server`
currently serves only written-answer OCR; general local AI is not available.

Windows Kokoro voices are selectable (Dora, Sara, Heart, Emma, Alex, Santa), plus the
Dii Piper voice (CC BY-NC-ND, personal use). The teacher picked in Settings picks the
voice; Piper stays the default until the listening comparison.

**How the code is organized:** `app → ui → engine → {study, ai, audio, pdf, handout}`.
The handout crate lays pages out with Typst and also serves the in-app reader
(`kg_handout::paginate`: page images through `typst-render`, text boxes for selection).
Engine owns state; slow work runs in workers and returns as events applied in
`Engine::poll`. UI text only via `locales/*.yml` (`t!`); tests fail on missing keys.
Repo text in English; user-facing app text pt-BR first. No `unwrap/expect/panic` outside
tests (workspace lints).

**How to verify:**
- `cargo fmt && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
- Screens to PNG: `KG_SNAPSHOT_DIR=<dir> cargo test -p kg-ui -- --ignored`
- Against the real AI (`.env`, which overrides global env vars):
  `cargo run -p kg-ai --example live_check`,
  `cargo run -p kg-engine --example e2e -- edital.pdf`,
  `cargo run -p kg-engine --example board_check -- edital.pdf prova.pdf gabarito.pdf`
- Voice: `cargo run --release -p kg-audio --example voice_check -- %LOCALAPPDATA%/KnowGiver/models small out.wav`

**Not verified by an agent:** live microphone loop end to end and Windows installer build
and installation (Inno Setup 6 is not installed here). The Windows portable ZIP was built;
its required app/runtime DLLs were checked in the archive and both bundled `llama-server`
binaries passed `--version`. Vulkan still relies on the computer's compatible GPU driver.

## Phase 1 — Foundation
- [x] Cargo workspace setup
- [x] Basic egui window and navigation
- [x] PDF upload and text extraction (`kg-pdf`, syllabus-aware excerpt for the prompt)
- [x] SQLite storage for plans and progress (`kg-study::store`, migrations)

## Phase 2 — Study Core
- [x] Study plan generation from edital (LLM, JSON mode, per-role, weeks × hours)
- [x] Display and navigation of the study plan (by week / by subject / by difficulty)
- [x] Progress tracking (topic status, lessons, quiz stats)
- [x] Basic quizzes (multiple choice, options shuffled, explanations)

## Phase 3 — Voice Lessons
- [x] Microphone capture (cpal, end-of-speech detection)
- [x] Local STT (Whisper on candle, pure Rust)
- [x] TTS response (Piper pt-BR, run as a child process)
- [x] Lesson conversation loop (STT → LLM → TTS, press the microphone to talk)

## Phase 4 — Polish
- [x] Settings (AI endpoint, per-task models, voice, models, language)
- [x] Review system (AI recall question + graded answer, or self-grade)
- [x] Better UI feedback during listening/speaking (voice orb)
- [x] Export progress (Markdown report)

## Later
- [x] Spaced repetition (SM-2)
- [x] Multiple editals
- [x] Offline model management (download, cancel, remove)
- [x] Packaging and installers (`scripts/package.ps1`: portable zip; Inno Setup installer)

## Phase 5 — Exam board material and study handouts

### Optional upload of past exams and board material
- [x] Attach PDFs to a plan: past exams (provas anteriores), answer keys (gabaritos), board handouts
- [x] Store them in SQLite, linked to the plan (`board_documents`, kind: exam / key / material)
- [x] Extract questions from past exams with the LLM (statement, options, answer from the key)
- [x] Link each question to the plan's topics (LLM classification, kept in the database)
- [x] Relevance filter: keep only what matches the edital's syllabus
  - Each extracted question or material section is checked against the plan's topics, and
    gets a topic plus a relevance level (relevant / partly relevant / out of scope)
  - Out of scope (other roles, subjects not in this edital, topics removed from the
    syllabus) is set aside, not used by quizzes, tutor or handouts
  - After each upload, a summary: "42 questions used, 11 set aside (Direito Tributário is
    not in this edital)", with a list to review and move items back in by hand
  - [x] The same material can be reused in another plan; relevance is computed per plan
        while question wording, alternatives and known answers are preserved
- [x] Quizzes for a topic: real board questions first, then generated ones in the same style
- [x] Tutor, quiz, review and handout prompts use the board material on the topic
- [x] Show the board's emphasis per topic (how often it is asked) on the Plan screen
- [x] Scanned PDFs: opt-in OCR fallback with the vision model (`MODEL_VISION`)

### Local OCR for written answers
- [x] PaddleOCR-VL 1.5 (0.9B) is the default backend; model files download from the pinned
      Hugging Face revision and are checksum-verified before installation.
- [x] Offer an explicitly selected external vision API for non-Copilot providers; Copilot
      always uses local OCR and never sends handwritten photos to a text-only model.
- [x] Build and bundle the pinned CPU `llama-server` runtime with native packages.
- [x] Include the pinned Vulkan runtime in Windows/Linux packages, prefer a detected
      compatible GPU for OCR, and retry with CPU if device discovery or GPU startup fails;
      macOS remains CPU-only.
- [x] Pick the OCR build by the dedicated card, as Nemotron does (2026-11-24): CUDA on
      NVIDIA (official llama.cpp b11960 CUDA 13.4 build and its CUDA libraries, about
      590 MB, pinned in `local-ai.toml`, downloaded with the model only where a
      dedicated NVIDIA card and driver are found, or later from the OCR screen),
      Vulkan on AMD and Intel Arc (the Vulkan device of the dedicated card, not the
      integrated one listed first on laptops), CPU without a dedicated card. Each GPU
      build falls back to the next and finally to the CPU. Measured (2026-11-24, one
      screenshot page, same 472-character transcript on every build):
      - RTX 3060 (Windows): the CUDA build installs next to the model in 30 s and the
        server is ready in 6.8 s (`cuda_runtime_installs_and_starts`, `#[ignore]`);
      - RX 5500 + i7-4770 (Linux, RADV; the Intel HD 4600 is not listed by llama.cpp):
        Vulkan ready in 2.9 s and the page read in 11.9 s, against 30.7 s and 59.6 s on
        the CPU, with the b11960 Vulkan build and the app's arguments.
      Still to check: the CUDA build on Linux, and an NVIDIA driver too old for CUDA 13
      falling back to Vulkan.
- [ ] Other local models stay on the CPU: Parakeet and Kokoro run on the sherpa-onnx
      CPU library (its GPU builds are CUDA-only and need cuDNN installed separately; no
      Vulkan), Whisper runs on candle's CPU build (its CUDA backend would have to be
      compiled with the CUDA toolkit), and Piper is CPU-only. Revisit if one of them is
      too slow on entry-level computers.
- [x] Bundle Windows app and `llama-server` Visual C++ CRT/OpenMP dependencies and the
      Vulkan loader with the package; validate the required files during packaging and
      include the Vulkan SDK license registry. End users do not need the Visual C++
      redistributable or Vulkan SDK; Vulkan acceleration still needs a compatible GPU driver.
- [x] Build the Windows portable package and verify its archive contains the app/runtime
      dependencies; smoke-test the CPU and Vulkan `llama-server` binaries. The Inno Setup
      installer build/install remains unverified because Inno Setup 6 is unavailable here.
- [x] Start the local OCR server in the background when the app opens with the local model
      installed, reuse it for image reading, and stop it when the app closes.
- [x] Add offline tests for OCR transcript handling, invalid/empty model responses, model
      file installation checks, Copilot OAuth flow boundaries, Vulkan device selection and
      CPU fallback, backend selection and saved preferences.
- [ ] Validate handwritten Portuguese quality and benchmark memory, CPU use and latency on
      real devices before publishing minimum hardware requirements.
- [ ] Run [docs/validation-discursive.md](docs/validation-discursive.md) with local OCR and
      compare its transcript with a human reading.
- [ ] Investigate Hugging Face's `PAIT-GGUF-100` scan notice for the pinned model before
      release; checksums verify the downloaded bytes, not whether model weights are safe.

### Written study material as PDF (apostilas)
- [x] Generate a written lesson per topic with the LLM: explanation, examples, common pitfalls, summary, practice questions with answers
- [x] Supply the stored edital excerpt and relevant board material to handout generation;
      constrain the prompt to the requested topic and invalidate caches when sources change
- [x] Review live handouts for syllabus fidelity, including multi-role and truncated editais
      (both checked examples stayed on topic)
- [x] Review pass for factual/exercise errors: content review plus blind solve of every
      exercise, keeping only exercises whose independent answer matches the key (v0.16.0)
- [x] Measure the residual error rate (v0.17.0): over 4 topics in 3 subjects the review
      made 24 corrections and the blind solve dropped 1 of 20 exercises (5%). Errors still
      slip through: both models agreed on "à semana passada" (should be "na semana
      passada"), and the reviewer itself wrote "advérbial" (should be "adverbial")
- [x] Optional verifier model (`MODEL_VERIFIER`) so a different family can solve blind
- [ ] Compare the drop rate with a verifier from another model family
- [x] Render to PDF in pure Rust (`typst` as a library), with embedded fonts
- [x] Export one topic, one subject or the whole plan as a single handout, with table of contents
- [x] Cache generated text in SQLite so regenerating the PDF is free; "write again" for a new version
- [x] Open handouts in the reader and export their PDFs from the handout library
- [x] Prepare everything at once (v0.19.0): optional on plan creation, or "Prepare
      everything now"; handouts plus a 10-question quiz bank per topic, then the plan PDF
      in the app's local data folder, with a progress panel and time estimate
- [ ] Run "prepare everything" on a real full plan (40+ topics) and record time, failures
      and rate-limit behaviour with 3 topics in parallel
- [x] Pictures in handouts (v0.26.0): one per topic and up to two per topic in sections,
      chosen by the writer and fetched from Wikipedia through the picture cache
- [x] Exercise cards and an answer key with a quick answer grid (v0.26.0)
- [x] Several roles in one edital (v0.24.0): roles are detected, the student picks one,
      and only that role's specific syllabus reaches the plan prompt

### Reading inside the app (v0.26.0)
- [x] Handouts screen: every generated handout with its reading progress
- [x] Reader: pages exactly as the PDF, continuous scroll, zoom, rendered in the
      background and kept near the current page
- [x] Highlighter in four colors by dragging over text; notes; side list that jumps to
      the page; highlights stored in SQLite
- [x] Last page and pages read are remembered; progress bar per handout
- [x] Save a PDF with the highlights drawn on it
- [x] A finished handout opens in the reader instead of an external program
- [x] Navigation (v0.27.0): previous/next page, typed page number, Page Up/Down,
      Home/End, and a Contents tab built from where each heading lands
- [x] Move the page by dragging (Move tool, or a drag away from text) and middle-click
      autoscroll (v0.27.0)
- [x] Remove a highlight from the side list (v0.27.0)
- [ ] Select across pages (today a highlight stays within one page)
- [ ] Use highlights in lessons, quizzes and reviews (the tutor revisits what you marked)
- [ ] Open PDFs that were not generated by the app (needs a PDF renderer; `hayro` is the
      pure-Rust candidate)

## Phase 6 — Identity, UI/UX and meeting-style lessons

### Lesson as a meeting, not a chat
- [x] "Call" layout: a large stage with the tutor, a smaller tile for the student with the
      mic level, and a control bar at the bottom (mic, interrupt, captions, end lesson)
- [x] Animated teacher avatar drawn in code (egui painter, vector shapes, no video):
  - idle: breathing and blinking
  - listening: looks at the student and nods while the mic level moves
  - thinking: looks up, with a small "thinking" gesture
  - speaking: mouth driven by the loudness of the TTS audio (simple lip-sync), gestures
- [x] Live captions under the stage instead of chat bubbles; the full transcript moves to a
      side panel that can be closed
- [x] Whiteboard next to the tutor: the model returns a few key points with each answer,
      written on the board while it speaks
- [x] Small diagrams or formulas on the whiteboard
- [x] Keyboard: hold Space to talk, Esc to interrupt
- [x] Teachers instead of avatar styles (v0.24.0): Helena, Lia, Rafael, Otávio, ink
      portraits ("Lorelei", CC0) that breathe, blink, nod and lip-sync; the tutor uses
      the teacher's name and gender
- [x] Richer whiteboard (v0.24.0): tables, timelines, mind maps, exam tips, examples and
      Wikipedia pictures
- [x] Lesson plan and an end (v0.26.0): three to five steps plus a final review, from the
      handout headings or the tutor's `ROTEIRO:` line; "Step n of m" and a completion card
      that offers the quiz
- [x] Lessons with content (v0.27.0): every handout section, grouped to the lesson
      length (Quick 3 / Normal 5 / Full 8 steps); each step carries its key points; the
      quiz's questions are given to the tutor so the lesson covers them
- [x] Taken lessons stick (v0.27.1): saved when the tutor closes the lesson, ticked in
      Today and the plan, "Retake lesson", and no longer suggested again
- [x] Code as code (v0.48.0): code the tutor writes mid-sentence goes to the board and
      the chat as a colored monospace block, never to the voice; quizzes and reviews
      show code the same way
- [x] Handout beside the review (v0.48.0): the topic's handout opens in a side panel
      while answering a review

### Visual identity
- [x] App icon (v0.25.0): the owner's engraving of Thoth as a baboon under the crescent
      moon, on a jade tile (`tools/icon.py`); used for the window, `.ico`, sidebar,
      cover plates and README
- [x] App icon, installer and window title bar generated from it
- [x] Brand palette: keep the calm teal and add a warm accent (amber) for highlights,
      progress and achievements
- [x] Typography: embedded open-license fonts (Literata for headings, Inter for text)
- [x] Icon set (Lucide SVG rendered with resvg, pure Rust) for navigation

### UX
- [x] "Today" home screen: what to study today, reviews due, next step, streak
- [x] Time studied per day on the Today screen
- [x] First-run onboarding: AI key → speech models → upload edital → first plan
- [x] Empty states with an icon and a single clear next step
- [x] Vector illustrations for empty states
- [x] Streaks and gentle milestones (no gamified noise)
- [x] Micro-animations: screen transitions, progress filling, toast entry
- [x] Interface sounds synthesized in code, one per kind of button, chimes for answers and
      a fanfare for finished work; celebrations (confetti, pulse, shake); every sound
      group and the animations can be turned off in Settings
- [x] Pause and play for the tutor's voice in lessons, keeping the rest of the reply
- [x] Review the whole flow for clicks saved (start a lesson straight from Today)
- [x] System tray: closing the window hides the app; a double-click reopens it and a
      single click opens the menu (open or quit)
- [x] Single running copy: a second launch shows the running window; after an update the
      new version waits for the old one to close
- [x] Optional startup at login and progress reminders, both off by default; reminders
      come while the student is away from the app (tray, minimized or in the background),
      never during a lesson, quiz or review, every 3 hours by default (30 minutes to
      8 hours in Settings), as a Know Giver popup with the subjects furthest behind
- [ ] Verify native tray, the reminder popup and startup installers on Windows, macOS and
      Linux

## Phase 7 — Natural voice, male and female

Piper's official Brazilian Portuguese voices (faber, cadu, jeff, edresson) are all male
and sound somewhat robotic. A female voice needs another engine.

### Quick wins on the current voice
- [x] Longer pauses between sentences (`--sentence_silence`), slightly slower default speed
- [x] Expose Piper `noise_scale` / `noise_w` in Settings (expressiveness, rhythm)
- [ ] Choose their defaults by listening tests (needs a person)
- [x] Text normalization before speech: legal abbreviations, ordinals, dates, law numbers
      and years, roman numerals after "inciso"/"título", percentages, money, brackets
- [x] Tutor prompt: short spoken sentences, no parentheses or lists, natural connectors
- [x] Softer playback: fades between chunks, loudness normalization, gentle
      high-frequency roll-off

### More natural engine (local)
- [x] Reproducible local listening harness (`kokoro_check`) for the three Portuguese
      voices, pinned runtime/model instructions, timings and logs
- [x] Kokoro-82M (Apache-2.0, runs on CPU): Brazilian Portuguese voices `pf_dora`
      (female), `pm_alex` and `pm_santa` (male), selectable on Windows since v0.15.2
- [x] Run it like Piper as a cancellable child process, with model installation/removal
- [x] Resolve pinned runtime's accented-text crash on Windows before enabling Kokoro there
- [x] Captions follow playback: a sentence appears when its audio starts (v0.26.1)
- [x] Kokoro with up to four threads (v0.26.1); the int8 bundle was slower on CPU
- [x] Voice programs download on Windows, Linux (x86_64, aarch64) and macOS, pinned
      with checksums: Piper 2023.11.14-2 and sherpa-onnx v1.12.20 (Kokoro, Parakeet)
- [ ] Piper on macOS: its official macOS archives are broken (an Intel binary without
      its libraries), so macOS uses the Kokoro voices; Settings says so. Revisit when a
      working build exists
- [ ] Keep Kokoro loaded between sentences (today each sentence starts the runtime
      and loads the 325 MB model again, about 2 s)
- [ ] English voices (Kokoro English speakers, Piper en_US/en_GB)
- [ ] Listening test against Piper on real tutor answers before making it the default
      (needs a person)

### Optional cloud voices (off by default)
- [x] OpenAI-compatible `/v1/audio/speech` backend: supports the contract used by OpenAI, LiteLLM, or a local
      Kokoro-FastAPI server
- [x] Clear notice that the tutor's text is sent to that service

### Voice settings
- [x] Choose **female or male**, then the voice, filtered by what is installed and supported
- [x] "Listen to a sample" button for the selected voice
- [x] Speed and pitch sliders
- [x] The teacher avatar (Phase 6) matches the chosen voice

## Phase 8 — Managed local AI (planned, not started)

**Goal:** the student picks "run the AI on this computer" and gets a working setup without
starting servers, downloading model files or typing an API key. The app checks the machine,
recommends a model, installs it after consent and runs the needed processes in the
background. When no supported setup meets the minimum, local mode stays off and the app
says why and what could change that.

**Status:** planning only. None of the components below ship today. What exists: the
student can point Settings → AI at any OpenAI-compatible endpoint, including a local
Ollama (`AiConfig` default `http://localhost:11434/v1`), with one model per task
(`ModelSet`) and a separate vision model. That manual path stays as it is.

### Target architecture

```text
Know Giver (Rust) ──HTTP, loopback──> LiteLLM (proxy) ──> llama.cpp server ──> model files (GGUF)
                                                        ▲
gpu-unlock (optional, boot time, Linux or Windows) ── prepares the GPU, never in the request path
```

- **Know Giver** keeps all orchestration in Rust: diagnosis, catalog, downloads, process
  supervision, health checks and settings live in `kg-engine` workers and report through
  `Event`s, like model downloads and the Parakeet server today. The AI client keeps
  talking OpenAI-compatible HTTP; local mode only changes the base URL, the key and the
  model aliases.
- **LiteLLM** is the gateway: one stable endpoint, per-task model aliases, a key, request
  limits and timeouts. It does not load or run models.
- **llama.cpp** (`llama-server`) loads the model and runs it on CPU or GPU (8.3).
- **gpu-unlock** belongs to hardware preparation. Local AI must work with it absent,
  unsupported or failed.

### Rust preference and external runtimes

The owner authorized these external projects. Each is integrated as published, not
rewritten in Rust, and runs outside the app process; orchestration stays in Rust.
Rust is preferred, not mandatory. Further C/C++ or other non-Rust dependencies are
allowed when technically justified; record their benefits and assess licensing,
packaging and maintenance costs.

- **LiteLLM** — <https://github.com/BerriAI/litellm>. Python, embedded in the installer
  and run as a managed child process bound to loopback. Use only the open-source part;
  features under the LiteLLM commercial license stay off. Confirm the license of the
  pinned version before shipping.
- **llama.cpp** — <https://github.com/ggml-org/llama.cpp>. C/C++ (MIT), the inference
  engine: its `llama-server` binary runs as a child process, like the sherpa-onnx runtime
  today. Not linked into the app.
- **gpu-unlock** — <https://github.com/Zagitta/gpu-unlock> on Linux (kernel module, C,
  GPL-2.0-only) and its Windows port **Windows-GPU-UNLOCK** —
  <https://github.com/impacifist/Windows-GPU-UNLOCK> (UEFI pre-boot tool, GPL-2.0-only).
  Optional, only on an explicit user action through the system's administrator prompt.
  Not bundled in the installer; NVIDIA firmware is never redistributed.

### Dependencies

- Existing: the model download code (`kg_audio::models::ModelStore`/`Fetcher`, which has
  no checksum or resume today), engine workers and events, `Settings`/`AiConfig`, the rule
  that images go only to a vision model, the vision probe (`check_vision`), the i18n
  system, and the packaging scripts (`scripts/package.ps1`, `scripts/package-unix.sh`).
- Order inside the phase: 8.1 → 8.2 and 8.3 in parallel → 8.4 → 8.5 → 8.6 → 8.8.
  8.7 depends only on 8.2 and 8.8's benchmark and can come last or never.
- Related items elsewhere: the optional CUDA build of candle (Whisper on the GPU shares
  VRAM with the model), "CUDA execution … unverified" under Not yet verified, and the idea
  of a local model as `MODEL_VERIFIER` (Next up #8), which a managed install would make
  easy to try.

### 8.1 Investigation
- [ ] Measure what the app already uses while a lesson runs: RAM and VRAM for Whisper or
      Parakeet, Kokoro or Piper, the reader and the UI, on Windows and Linux. These are
      the reserve the model must leave free.
- [ ] Write per-task needs from the current prompts: context length (edital excerpts,
      handouts with board material), output length (study plan, handout), JSON reliability
      (quiz, correction, written-answer grades), streaming latency (tutor first sentence)
      and vision (scanned editais, handwritten pages).
- [ ] Shortlist Portuguese-capable open models per task and size class, with license,
      quantizations and vision support; record sources and dates.
- [ ] Measure the installer with LiteLLM and llama.cpp embedded: size, start time,
      memory, and Windows antivirus behaviour with the embedded Python.

### 8.2 Hardware diagnosis
- [ ] Detect OS and architecture; CPU model, cores and instruction sets (AVX2, AVX-512,
      NEON); total and available RAM.
- [ ] Detect GPUs: vendor, device ID, VRAM total and free, driver version. NVIDIA, AMD,
      Intel and Apple, with a source per platform (to investigate: NVML, DXGI, Metal, sysfs,
      or llama.cpp's own device listing).
- [ ] Detect which inference backends really work (CUDA, Vulkan, ROCm/HIP, SYCL, Metal,
      CPU) by asking the chosen engine to list and initialize devices, not by guessing from
      the GPU name.
- [x] For local manuscript OCR, probe llama.cpp's Vulkan device list on Windows/Linux,
      select supported hardware devices and retry with the CPU runtime if GPU startup fails.
      Physical-device compatibility and performance still need validation on each vendor.
- [ ] Check free disk space for download, unpacking and running (download and installed
      size counted separately).
- [ ] Subtract the app's own use (8.1) and a safety margin from available memory.
- [ ] Keep a fingerprint of hardware, driver, engine and model; when it changes, run the
      diagnosis again before starting local mode.
- [ ] Keep a versioned compatibility matrix in the repo (OS, hardware, driver, backend,
      engine version, model, quantization), each row marked **verified**, **experimental**
      or **incompatible**, with who tested it and when.
- [ ] Evaluate NVIDIA without unlock, AMD, Intel, Apple Silicon and CPU-only on their own
      backends. A missing gpu-unlock never blocks local mode by itself.

### 8.3 Inference engine: llama.cpp
Chosen 2026-10-29 for its hardware coverage (CUDA, Vulkan, ROCm/HIP, SYCL, Metal, CPU),
prebuilt Windows/Linux/macOS binaries, GGUF models, an OpenAI-compatible server, vision
models and grammar-constrained JSON. Alternatives considered: `mistral.rs` (Rust, narrower
hardware), Ollama (its own model store overlaps an app-managed catalog), candle in process
(serving and vision would be ours to build), vLLM-style server stacks (not for a desktop).
- [ ] Pin one `llama.cpp` release; list which of its builds the app uses per platform
      and backend, with SHA-256 in the manifest (see Decisions).
- [ ] Use the engine's device listing for the backend check in 8.2.
- [ ] Check vision models (multimodal projector files), JSON grammar and streaming through
      LiteLLM with the app's real prompts.
- [ ] Settings per model: context size, GPU layers, threads (leave cores for STT/TTS),
      batch size; from the catalog, not typed by the student.

### 8.4 LiteLLM integration
- [ ] Generate the LiteLLM config from the app: only local engine backends, one alias per
      task (`kg-study-plan`, `kg-tutor`, `kg-vision`, …) mapped to installed models, no
      external providers in local mode.
- [ ] Bind LiteLLM and the engine to `127.0.0.1` on free ports; protect LiteLLM with a
      random master key kept in the app's settings and the engine with its own key or a
      loopback-only socket; turn off the admin UI, telemetry, callbacks and spend
      database.
- [ ] Start, health-check (LiteLLM and engine), stop and restart from a supervisor worker in
      `kg-engine`; restart with a limit and backoff; stop both processes on app exit and
      clean up leftovers on the next start, as the Parakeet server does.
- [ ] Pin LiteLLM and llama.cpp in the manifest; updates only through an app release,
      with the same checks as a first install.
- [ ] Map errors (engine not ready, out of memory, model missing, timeout) to `AiError`
      kinds the UI already translates, with new keys where needed.

### 8.5 Model catalog and installation
- [ ] The model part of the `local-ai.toml` manifest (see Decisions): source and revision, license,
      SHA-256, download and installed size, quantization, context, memory needed at that
      context (weights + KV cache + engine overhead), and capabilities per task (text,
      structured JSON, tools if ever needed, vision).
- [ ] Recommend from the diagnosis: Portuguese quality on the app's tasks, latency,
      context and running memory with room for STT/TTS. Fitting the file into VRAM is not
      enough.
- [ ] After the student accepts the size: download with progress, cancel, resume
      (HTTP ranges) and SHA-256 check, staged so an interrupted install never looks
      installed; remove frees the space. Extend the existing downloader rather than add a
      second one, so speech models gain checksums and resume too.
- [ ] Per-feature availability: a text-only setup enables lessons, plans, quizzes and
      handouts, and marks image features (scanned editais, written answers) unavailable
      with the reason. A text model never receives images.
- [ ] Optional vision model as a separate install, checked with the existing vision probe.

### 8.6 Setup experience
- [ ] A clear choice in Settings → AI and onboarding: external API or on this computer.
      The external settings are kept, so switching back needs no retyping.
- [ ] Diagnosis and recommendation before anything is installed: what was found, the
      recommended model, download and disk size, expected speed, what will not work
      (for example, no vision).
- [ ] Local mode sends no AI request outside the machine. Downloads of components and
      models come only from pinned sources. Wikipedia pictures and update checks stay on;
      Settings lists the services the app still reaches.
- [ ] No automatic fallback to an external API; if the local service fails, the app says
      so and offers retry, a smaller model, or switching mode on purpose.
- [ ] Status in the app: starting, ready, busy, stopped, failed, with the reason.
- [ ] All new UI text through `locales/*.yml` in every locale.
- [ ] Heavy work (diagnosis, downloads, test runs, process start) in workers; the UI
      stays responsive.

### 8.7 Optional gpu-unlock
Upstream, checked 2026-10-29:
- **Linux, gpu-unlock 2.0.0:** kernel module loaded at boot with a kernel command-line
  parameter. Ampere (RTX 30) stable, Ada (RTX 40) and Turing (RTX 20) experimental,
  Blackwell (RTX 50) unsupported, laptops mixed.
- **Windows, Windows-GPU-UNLOCK 0.3.1 (source-only pre-release):** a UEFI tool picked from
  a boot entry before Windows starts. It needs Secure Boot off, BitLocker off, a separate
  FAT32 EFI partition, Python and clang, and firmware files the user obtains. Success is
  reported per card and system (RTX 3060–3090 Ti), not per model.
- Both remove a cap on FP16/BF16/TF32 tensor math. Upstream's own reports show little gain
  for quantized llama.cpp models (0–15%) and none for token decoding, which dominates
  tutor replies.

Tasks:
- [ ] Check exact compatibility against the pinned upstream versions: PCI device IDs,
      OS, kernel and headers or UEFI and boot setup, driver, Secure Boot and disk
      encryption. Never assume every CUDA card qualifies.
- [ ] Explain before enabling: administrator rights, boot changes, a reboot, what changes
      and how to undo it; then run the allowed steps through the administrator prompt
      after consent.
- [ ] Enable only on an explicit request, never silently.
- [ ] Verify after reboot (Linux kernel log; the Windows tool's own check). Offer disable
      (Linux: remove the boot parameter; Windows: boot the normal Windows entry and the
      port's restore script), uninstall, and recovery steps.
- [ ] Benchmark the app's real workload with and without it on llama.cpp and the chosen
      model; recommend it only with a measured gain. Never promise a speedup.
- [ ] If it is unavailable or fails, local mode runs normally when it is otherwise viable.

### 8.8 Validation
- [ ] Minimum profile per feature (tutor, study plan, quiz/correction, handout, vision),
      set from measurements on real machines, not universal RAM/VRAM numbers.
- [ ] A short trial run after install and after any fingerprint change: model loads, peak
      memory with STT/TTS loaded, time to first token, tokens per second, one valid JSON
      answer, and the vision probe when a vision model is installed.
- [ ] Out-of-memory and start failures: detect them, stop cleanly, explain, and offer a
      smaller model or shorter context.
- [ ] Tests for the supervisor, catalog checks, config generation (loopback only, no
      external providers) and availability rules with simulated processes.
- [ ] Fill the compatibility matrix with at least one verified row per supported backend.
- [ ] Measure LiteLLM's overhead against calling `llama-server` directly (latency to first
      token, memory) and record it.

### Decisions (2026-10-29, owner)
- **Inference engine:** `llama.cpp` server, with an exception like LiteLLM's.
- **LiteLLM packaging:** embedded in the installer (pinned Python runtime and hashed
  wheels, no Docker, nothing installed system-wide).
- **LiteLLM stays** as the proxy even with a single local engine; its overhead is
  measured and recorded (8.8), not a reason to drop it.
- **gpu-unlock on Linux and Windows:** the Windows port is included in the exception.
- **Privileged steps:** the app asks for consent, then calls the system's administrator
  prompt (UAC on Windows, `pkexec`/polkit on Linux). Steps the app must not do for the
  student, such as turning off Secure Boot or BitLocker or changing firmware settings, are
  explained with instructions and checked afterwards, never done silently.
- **Network features stay on in local mode:** Wikipedia pictures in handouts and update
  checks keep working. The local-mode promise covers AI requests; Settings says which
  other services the app still reaches.
- **Catalog and matrix: one manifest, used like a lockfile** (recommended by the agent;
  the owner wants components installed like package dependencies):
  - A versioned `local-ai.toml` in the repo lists every pinned component (LiteLLM,
    llama.cpp builds per platform/backend, models) with source, revision, license,
    SHA-256 and sizes, plus the compatibility matrix rows.
  - The packaging scripts read it to fetch and verify what the installer embeds: LiteLLM
    and the llama.cpp CPU and Vulkan builds.
  - The app embeds the same file at build time (`include_str!`). After diagnosis it
    fetches what is too large or too specific for the installer the same way, with
    consent: models, and the CUDA or ROCm build of llama.cpp when such a GPU is found.
  - Changes only through a release, so each version ships the set that was tested with it.
    A generated `docs/local-ai-compatibility.md` shows the matrix for people.

### Still open
- Installer size with LiteLLM and llama.cpp embedded, and Windows antivirus behaviour with
  the embedded Python; measure in 8.1.
- How far Windows-GPU-UNLOCK can be guided: it needs Secure Boot off, BitLocker off, a
  separate FAT32 EFI partition and firmware files the user obtains; decide whether the
  app offers it on Windows or only links to its instructions after the benchmark.

### Acceptance criteria
- **Compatible hardware:** diagnosis recommends a catalog model; after consent it downloads,
  verifies, starts LiteLLM and the engine on loopback, passes the trial run, and a lesson,
  a quiz and a study plan work with nothing sent outside the machine.
- **GPU without gpu-unlock support:** the GPU is used through its normal backend, or CPU if
  none works; gpu-unlock is shown as unavailable with the reason and nothing else is
  blocked.
- **Insufficient computer:** local mode stays disabled with the measured reason (for example
  "4 GB free, the smallest supported setup needs 6 GB with voice loaded") and the
  possible action (free memory, use an external API); no partial install is left.
- **Interrupted download:** resumes from where it stopped or restarts cleanly; a corrupt or
  partial file never counts as installed; cancel removes the temporary files.
- **Service failure:** a crash or failed start of LiteLLM or the engine shows a clear
  status, restarts within the limit, then stops with an explanation and actions; no
  silent switch to an external API; no orphan processes after exit.
- **No vision model:** text features work; scanned-edital OCR and written-answer reading show
  "needs a vision model" with the option to install one; no image ever reaches a text
  model.

## Phase 9 — Proxy mode: several keys and models with fallback (planned, not started)

**Goal:** the student registers several AI services, keys and models, including many free
plans, and puts them in an order. The app sends each request to the first one and, when
it fails or hits its limit, moves to the next, so lessons keep going without the student
changing settings. Free plans have low daily limits; stacked together they can cover a
study day without paying.

**Status:** planning only. Today the app has one provider, one key and one model per task
(`AiConfig`, `ModelSet`). Proxy mode builds on Phase 8: the same LiteLLM proxy on
loopback, supervised by `kg-engine`, with llama.cpp running the local model, so the local
model can be the first or the last link of the chain.

```text
Know Giver ──loopback──> LiteLLM (proxy mode)
                           ├─ 1. Groq free (key A)
                           ├─ 2. Gemini free (key B)
                           ├─ 3. OpenRouter :free model (key C)
                           └─ 4. llama.cpp on this computer (always available, slower)
```

### 9.1 Settings
- [ ] A "Proxy mode" option in Settings → AI and in the first run's AI step, next to a
      single service and "on this computer".
- [ ] A list of entries, each with provider (from `PROVIDERS`), key, model and an
      optional name; add, edit, remove, reorder by dragging, turn an entry off without
      deleting it. Free plans from the Free tab can be added in one click with their
      suggested model.
- [ ] A connection check per entry (the existing test) and for the whole chain.
- [ ] Separate chains per task where it matters: text tasks, structured JSON (study plan,
      quizzes, grading) and vision. A vision chain holds only models that see images; a
      text model never receives an image, even as a fallback.
- [ ] Keys stored like today's key, then in the system keychain (see Next ideas); never
      shown in full after saving, never in logs.

### 9.2 Fallback rules
- [ ] Move to the next entry on rate limit (429), quota exhausted, timeout, server error
      or a model the account cannot use; never on a bad request the next one would also
      reject.
- [ ] Remember an exhausted entry until its limit resets (the `Retry-After` header or
      the plan's daily reset) and skip it meanwhile, so each request does not wait on it.
- [ ] A reply that fails the app's checks (invalid JSON, wrong scores or quotes) can be
      retried on the next entry, with a limit.
- [ ] A streamed lesson reply that fails midway restarts from the next entry without the
      student hearing the half sentence twice.
- [ ] When every entry fails: a clear message with each entry's reason, as errors are
      shown today.

### 9.3 Proxy configuration
- [ ] Generate the LiteLLM config (`model_list`, `router_settings`, `fallbacks`,
      cooldowns, retries and timeouts) from the app's settings; loopback only, random
      master key, admin UI, telemetry and spend database off, as in 8.4. Keys go to
      the process through environment variables (`os.environ/…` in the config), never
      written into the config file.
- [ ] Without Phase 8 installed (no local model), proxy mode still works with external
      entries only; LiteLLM ships with the installer either way (see Decisions in Phase 8).
- [ ] Map LiteLLM errors to the `AiError` kinds the UI translates.

### 9.4 Transparency and rules
- [ ] Show which entry answered each request (a small label in lessons and a log in
      Settings) and how much of each free plan was used today, when the service reports
      it.
- [ ] Show each entry's data note (free plans that may train on what is sent, from
      `Provider::free_tier`); the order the student sets is the order data goes out.
- [ ] Do not offer several keys of the same service to get around its limits: several
      accounts on one free plan usually break its terms. The chain mixes services; more
      than one key per service is for the student's own separate accounts (for example
      work and personal) and the UI says so.
- [ ] Mainland China: only services offered there (`Provider::offered`).
- [ ] Update `docs/legal` (all languages and regions) to say requests may go to several
      services in the student's order, and bump `TERMS_VERSION`.

### Acceptance criteria
- With three free entries and the first at its limit, a lesson, a quiz and a study plan
  complete on the second without the student doing anything, and the label shows which
  one answered.
- A vision request never reaches a text-only entry.
- With every external entry failing and a local model installed, the request completes
  on this computer; without one, the message lists each entry's reason.
- No key appears in logs, in the LiteLLM config left on disk after exit, or in error
  messages.

## Phase 10 — Lesson types: straight to the point, balanced, in depth (planned, not started)

**Goal:** the student chooses how deep each lesson goes, at the moment they start it:
- **Straight to the point (summary):** what the exam asks about the topic, the rules
  and the usual traps, one example, short checks. For reviewing, for the days before the
  exam, or for a topic already known.
- **Balanced:** today's normal lesson; every point of the handout, one example and one
  check each.
- **In depth:** the reasoning behind each rule, exceptions, several examples, how the
  board has asked it in past exams, links to related topics, more checks and a longer
  written question at the end. For a new or weak topic.

**Status:** a global "Lesson length" exists in Settings (`LessonLength`: Quick, Normal,
Full) and only changes the number of steps and checks (`max_steps`, `teaching`). It
applies to every lesson until changed.

- [ ] Pick the type when starting a lesson (three options on the lesson start, the
      Settings value as default), not only in Settings.
- [ ] Rename the levels in every locale to the three types, keeping the saved values
      (`quick`, `normal`, `full`) so settings and old lessons still load.
- [ ] The type changes the content, not only the length: what each prompt asks for in
      every `crates/ai/prompts/<lang>/` and in `LessonLength::teaching`, following the
      region's exam culture (`culture.rs`).
- [ ] Suggest a type from the student's data: a topic never studied or with low quiz
      scores suggests in depth; a topic mastered or an exam date close suggests straight
      to the point. The student always decides.
- [ ] Change during the lesson: "go deeper" and "make it shorter" buttons (and the same
      by voice) adjust the remaining steps without restarting.
- [ ] Remember the last type per topic and show it in the topic's history.
- [ ] Handouts and quizzes follow the type: a summary handout (one page of rules and
      traps) for straight to the point, the full handout for in depth; quiz size and
      difficulty to match.
- [ ] Every UI text in the five locales; README sections and screenshots updated in each
      language.

**Acceptance criteria:** the same topic in the three types gives visibly different
lessons (length, number of examples, past-exam questions, final check), and switching
mid-lesson keeps what was already covered.

## Phase 11 — Goals and achievements (started)

**Goal:** reward steady study the way Steam rewards play, with achievements, goals and a
profile of progress, without turning the app into a game. It stays calm: no countdowns,
no loss messages, no comparison with other students unless they choose it.

**Status:** challenges and stickers shipped in 0.38.0, with levels; 0.39.0 added the mock
exam families: 164 in 36 families.
Goals the student sets, hidden achievements, the profile and streak rules below are still
to do.

- [x] Challenges with an original sticker each, computed in code from saved study
      (`kg_study::challenge`, a table of families and targets), never by the AI. Per plan:
      lessons and lesson days, quizzes, right answers, perfect (5+ questions, all right) and
      high (80 %+) quizzes, missed questions won back, a clean mistakes notebook, topics
      studied and the share of the notice, every subject started, plan weeks complete (the
      plan's check-mark rule) and the whole plan, topics, subjects and the whole notice
      mastered, spoken reviews, past exams, handouts read, highlights, handouts made,
      written answers and their estimated scores, mock exams handed in and their scores
      (70 %+ and 90 %+, since 0.39). Overall, once: study hours, study days, a
      long day, plans made, totals of lessons, quizzes, right answers and mastered topics,
      and stickers collected. Keys are stable; First Step, Comeback, Plan in Motion and Week
      on Track keep their names.
- [x] Levels inside a family with growing targets and Steam-like progress on locked
      ones ("12 / 30"): the rim's colour (bronze, silver, gold, jade) and one to three dots.
- [x] Achievements screen: one line per family with the next level, progress and a
      button to the lesson, quiz, review, board, handouts or written answers; targets a
      plan is too small for are said so; the next one on Today; a showcase of every sticker
      grouped and filtered, with details on hover. Unlocks are kept per plan (unique per
      challenge and plan, kept when the plan is deleted) or once overall, recomputed on
      start, so study saved before a grant or before this version is recognised; a day the
      history cannot tell is shown as such. The notice waits until no lesson, quiz question
      or review is open, is shown once, and many at once become one line.
  - Gap: right answers to old mistakes were not recorded before this version (the
    mistakes notebook deleted them), so won-back questions count only from now on; the
    screen says so. Reviews are dated from now on (`review_log`); an older review counts
    with an unknown day. Handouts read and topics mastered have no day on record, so a
    grant found on start says the day is unknown.

- [ ] Achievements (medals) computed in code from saved data, never by the AI:
  - consistency: first lesson, 7 and 30 days in a row, study hours per week;
  - performance: quiz above 80 % on a topic, a whole subject mastered, a written answer
    with a high score, improvement on a weak topic;
  - coverage: every topic of the edital studied once, the full plan reviewed before the
    exam date;
  - voice and writing: first voice lesson, first handwritten answer corrected.
  Each has an icon, a name, a description, the unlock date and its rarity among the
  student's own achievements (Steam shows the share of players; here there is no
  server, so no global share).
- [ ] Hidden achievements shown as "secret" until unlocked, a few only.
- [ ] Goals the student sets: hours per week, topics per week, a target quiz score by a
      date; the study plan suggests realistic values from the exam date and the
      student's pace. Progress on the home screen, a gentle note when a week is missed.
- [ ] Profile screen: level and experience from study time and results (not from clicks),
      showcase of chosen medals, calendar heat map of study days, history per subject.
- [x] Quiet unlock notice (a small toast with the medal and a sound that can be turned
      off), never in the middle of a lesson; collected at the end. Sound and confetti
      since v0.45.1.
- [ ] Streaks forgive: one rest day per week keeps the streak, and travel or illness can
      be marked so it does not break.
- [ ] Everything local in SQLite, kept per plan and in total; export with the rest of
      the data. Optional sharing later (an image of the profile), never an online
      ranking by default.
- [ ] Achievement names and descriptions in the five locales; icons in the app's visual
      identity, not stock trophies; README sections and screenshots in each language.

**Acceptance criteria:** a student who studies a week sees achievements unlocked from
real data, progress on locked ones and on their own goals, and nothing interrupts a
lesson.

## Phase 12 — Mock exams (simulados) (started)

**Goal:** a whole exam in the notice's format, against the clock, on screen or on paper,
graded in code, so the student rehearses the real sitting.

**Status:** stage 1 shipped in 0.39.0. Stage 2 (reading a photo of the printed answer card)
is next, in 0.40.

- [x] The exam's format per plan (`kg_study::mock::ExamFormat`): time, sections per plan
      subject with questions and points each, multiple choice (2 to 5 options) or
      true/false, wrong cancels right, essay. Read from the notice's rules (the text before
      the syllabus) by the AI (`exam_format` prompt, five languages) and kept only when its
      counts are written in the notice; otherwise estimated from the plan's subjects. The
      student can change every number; the source is shown (notice, estimate, student).
- [x] Questions written per subject in batches of ten, three at a time
      (`exam_questions` prompt), spread over the plan's topics, starting further down each
      subject on every new exam; past exams on the board guide the style. Checked in code:
      option count, answer index, empty and repeated prompts; options shuffled; a short
      batch asked once more. Essay proposal from the written-answer pipeline when the
      notice has a written test.
- [x] Printable PDF (Typst, `crates/handout/templates/exam.typ`): booklet in two columns,
      numbered essay sheet, answer card with fixed geometry (`CardLayout`, millimetres) and
      four corner markers; the exam's code on every page.
- [x] Timed sitting: deadline from the saved start time, so closing the app does not stop
      it; answers saved as marked; one sitting at a time; sticker notices wait. On screen
      or answer card only (for paper). Handing in after the time is allowed and shown.
- [x] Grade in code against the saved key, per subject with points and the
      wrong-cancels-right rule; missed questions to the mistakes notebook; essay to Written
      answers; answer key with explanations. Ten challenges (`mocks`, `mocks_high`,
      `mock_top`).
- [ ] Stage 2 (0.40): photograph the printed answer card; find the four markers, correct
      the perspective and read each bubble's darkness at the `CardLayout` positions, in
      pure Rust, no AI; the student checks the grid read on screen before it is graded.
      The exam code on the card picks the exam.
- [ ] Average and trend across mock exams per subject on Progress; a suggested topic
      list from the subjects that lost the most points.
- [ ] Cut-off score from the notice, when it has one, shown beside the result.

**Acceptance criteria:** with a real notice, the format read matches the notice (or the
student fixes it in a minute); a generated exam prints cleanly; a sitting survives closing
the app; the grade matches a hand count.

## Not yet verified
- Move to another computer (v0.46.0): checked by engine tests (a backup carried between
  two data folders with a handout, without the AI key or the account session, the
  receiving computer's session and a backup of its study kept, a damaged file refused).
  Not yet tried between two real computers, between Windows and macOS or Linux, or with a
  large backup (many photos of written answers).
- Mock exams (0.39.0): checked by unit tests (format bounds, the notice's numbers,
  batches, question checks, grade with and without wrong-cancels-right), engine tests (a
  sitting graded with mistakes to the notebook, a sitting kept across a restart, the PDF
  written), PNG renders of the PDF and GPU screenshots in the five languages
  (`mock_snapshots`). Not yet run against a real model and a real notice (reading the
  format, writing 60+ questions, the essay proposal), not yet printed on paper.
- Challenges and stickers (0.38.0): checked by engine tests on a database file
  closed and reopened (partial progress, completion, two plans, the same study checked
  twice, a grant missed before closing, overall stickers won once, a 0.37 database
  migrated), by rendering every sticker in colour and grey, by GPU
  screenshots in the five languages (`challenges_snapshots`), and with the release
  build on a copy of a real 0.37 database. Not yet clicked through by hand on an
  installed build; F11 and the hover not checked on macOS and Linux.
- Account sign-ins (0.37.0):
  - Checked live on Windows on 2026-11-03 (`cargo run -p kg-engine --example
    accounts_live -- page.jpg`): ChatGPT sign-in, model list, lessons and a handwritten
    page read as JSON; Claude Code lessons and the same page; Copilot lessons.
  - ChatGPT: a token refresh after an hour, and sign-out with revocation.
  - Claude Code: `claude auth login` started from the app on a computer that never signed
    in, and the in-app install with the official installer on Windows, macOS and Linux.
  - Copilot: the bundled CLI returns an empty model list (and auth info the SDK cannot
    read) although lessons work, so Settings only offers the suggested models. Recheck
    after the next `github-copilot-sdk` update.
  - The Inno Setup task that installs Claude Code (compiled in CI, not run).
- Exam culture by region (v0.34.0): someone who studied for exams in each region should
  review its note (`crates/ai/src/culture.rs`): boards, question formats, written-test
  conventions and grading scales. Notes are in Portuguese and English only; Japanese,
  Korean and Chinese prompts get the English note.
- Free plans (v0.34.0): checked on 2026-10-30 from public pages and third-party summaries.
  Confirm each with a real free key: Gemini, Mistral Experiment, Groq, NVIDIA, GitHub
  Models (`models.github.ai/inference`), OpenRouter `:free` models, Zhipu GLM-4.7-Flash and
  SiliconFlow. Cerebras ended its free plan in July 2026 and is not listed as free.
- Updates and one-line installs (v0.33.0): need the first published release.
  - The release job, its asset names and `SHA256SUMS.txt` on a real tag.
  - `scripts/install.sh` on macOS (Apple silicon) and Linux, and `scripts/install.ps1` on
    Windows, from the README commands.
  - In-app update end to end: the bar, download, checksum, silent installer on Windows (it
    closes the app and opens the new version) and the install script on macOS and Linux.
  - Fallback when GitHub's API limit is reached (v0.48.1): the release page's redirect gives
    the version; checked live against a real release, the in-app bar not yet seen this way.
  - No Intel macOS or ARM Linux package yet: those systems get the release page.
  - Desktop shortcut question and uninstallers (v0.33.1): the Inno uninstaller's study-data
    question on Windows, and `uninstall.sh` on macOS and Linux.
- Chinese and Japanese (v0.32.0): a native speaker should review each language.
  - Japanese, Simplified and Traditional UI texts and prompts. Traditional was converted
    from Simplified with OpenCC (Taiwan phrasing) and corrected by hand; Hong Kong usage
    differs in places.
  - Lessons, quizzes, handouts and grades with a real model in each language.
  - Fonts on macOS and Linux (the font paths there are not tested).
- Interface sounds and lesson pause (v0.45.1): listen to every cue on real speakers and
  headphones (volume against the tutor's voice, whether the hover tick tires over a long
  session); check that a cue never reaches the transcription; pause and play mid-reply
  with Kokoro, Piper and a cloud voice; whether 1.6 s still cuts students off.
- Korean (v0.44.0): a native speaker should review the UI texts, prompts and README;
  lessons, quizzes, handouts and grades with a real model in Korean; the Hangul font
  paths on macOS and Linux. The legal texts for South Korea are drafts that need review
  by a Korean lawyer before a public launch there.
- Mainland China AI services (v0.32.0): endpoints, key pages and model names of Zhipu
  BigModel, Alibaba Bailian, Moonshot (mainland), Baidu Qianfan, Tencent Hunyuan and
  Volcano Engine Ark were written from memory; confirm each with a real key.
- Legal texts for Japan, Taiwan, Hong Kong, Singapore and the Partner Access Terms
  (v0.32.0): drafts that need review by a local lawyer in each place before a public
  launch there.
- First run with real keys (v0.31.0):
  - **Load my models** on each provider: which `/models` lists answer, and Anthropic's
    with a Bearer key;
  - the suggested model names, which change often (checked 2026-10-29);
  - Claude through Anthropic's OpenAI-compatible endpoint, with `temperature` left out;
  - GPT-5 with `max_completion_tokens`;
  - an existing install going through the setup and keeping its plans.
- Written answers with real handwriting and the owner's vision model (v0.29.0–v0.30.1):
  transcript faithfulness, photo warning thresholds, grades against a human correction;
  see [docs/validation-discursive.md](docs/validation-discursive.md).
- English prompts with the real model (v0.30.0): markers kept, lessons, handouts and
  quizzes in English.
- Vision requests with short reasoning (v0.30.1): a dense page read on the first try.
- Lesson depth with the real model (v0.27.0): does the tutor cover every key point and
  every quiz subject before `ETAPA:`, and how long do Normal and Full lessons take?
- Reader autoscroll and dragging with a real mouse (v0.27.0).
- Long spoken answers with the owner's microphone after the turn changes (v0.26.2):
  no cut-offs mid-sentence, and fewer wrong verbs.
- Captions in step with the voice in a live lesson, for Piper and Kokoro teachers,
  including interruptions and a voice failure mid-reply (v0.26.1).
- Lesson plan with the real model: `ROTEIRO:` / `ETAPA:` / `FIM` lines (v0.26.0).
- Reader with a long whole-plan handout: memory, scrolling and render times.
- Handout pictures chosen by the live writer, and how often Wikipedia has one.
- Microphone changes of v0.25.0 with the user's microphone (quiet speech, echo).
- Kokoro Portuguese listening comparison against Piper on real tutor answers. Accented
  text now reaches the Windows runtime; subjective quality is still open.
- Handout factual correctness: the review pass reduces errors (see Phase 5) but does not
  eliminate them.
- Tutor answers in lessons are not fact-checked.
- Voice loop with a real microphone and speakers.
- Installer build/run; Inno Setup 6 compiler was prepared locally but the final release
  installer was not built before the user requested closing work.
- CUDA execution and native Linux/macOS packages (tooling is implemented).

## Next ideas
- [ ] Voices in Chinese and Japanese:
  - speech recognition with SenseVoice (zh, yue, ja) on the sherpa-onnx runtime;
  - Kokoro's Mandarin voices; check whether its Japanese voices run on sherpa-onnx;
  - Cantonese through a cloud voice;
  - turn end on `。？！`; per-language fillers (「えーと」, 「嗯」);
  - Traditional to Simplified before a Mandarin voice.
- [ ] Voices in Korean: speech recognition and a Korean voice; until then Korean lessons
      are typed.
- [ ] Count characters instead of words for Chinese and Japanese written answers (字数,
      原稿用紙), and 원고지 character counts for Korean: unreadable threshold, rewrite
      detection, line limits.
- [ ] Whiteboard pictures from the Wikipedia of the app's language (today Portuguese).
- [ ] Code-side prompt snippets (`PromptLanguage::pick`) in Chinese, Japanese and Korean; today
      they fall back to English inside prompts that are otherwise translated.
- [ ] Native Anthropic Messages API client for Claude: Anthropic calls its
      OpenAI-compatible endpoint a testing aid, not a production path (`response_format`
      and `reasoning_effort` are ignored there; no prompt caching).
- [x] Connect GitHub Copilot through the official Copilot SDK and its supported CLI
      account sign-in. Do not reuse private CLI tokens or reverse-engineer endpoints;
      sign-in credentials remain managed by the CLI and the computer's credential store.
- [x] ChatGPT sign-in through OpenAI's *Sign in with ChatGPT* for open-source and local
      apps (dynamic registration as "Know Giver", not the Codex CLI's client), requests on
      the Responses API with the student's plan.
- [x] Claude through the unmodified Claude Code binary, signed in with the student's own
      Claude account (Anthropic allows this; using Claude.ai credentials directly in a
      third-party app is not allowed). The owner accepted Anthropic's Commercial Terms for
      running Claude Code in the product and chose to show the Claude logo on its sign-in.
- [ ] Faster Claude Code answers: each request starts `claude -p` (about 3 s to the first
      word in a live check); a long-lived `--input-format stream-json` session per lesson
      would save the start-up.
- [ ] Periodic checks that the account sign-ins still work; today only offline tests run
      in CI, and the three breaks found on 2026-11-03 (host ID format, Copilot SDK's
      sign-in folder, `GITHUB_TOKEN` overriding the sign-in) were caught by hand:
  - weekly GitHub Actions job without credentials: the ChatGPT authorize URL with our
    real parameters does not answer `invalid_authorize_request`, OpenAI's keys and
    sign-in metadata load, every flag we pass still appears in the latest `claude
    --help`, and the workspace builds and tests against the latest `github-copilot-sdk`;
    a failure opens an issue;
  - optional weekly run on a signed-in computer (scheduled task) of `cargo run -p
    kg-engine --example accounts_live -- page.jpg`, with a short lesson per account and a
    handwritten page through each vision service and the local OCR, saving a report. It
    uses a little of each plan; credentials never go to CI.
- [ ] DeepSeek account sign-in in the *Sign in with an account* tab, like ChatGPT, Claude
      and Copilot, so a student with a DeepSeek account needs no API key. First check that
      DeepSeek documents a sign-in flow third-party apps may use, and its terms for it;
      never reuse the web app's private tokens. Until then DeepSeek stays an API-key
      provider.
- [ ] Store the API key in the system keychain instead of the local database.
- [ ] Have a lawyer review `docs/legal` (LGPD; GDPR/UK GDPR; US state laws) before a
      public release.
- [ ] Security audit before a public release:
  - updater (engine `update.rs`): releases are checked by SHA-256 from the same release,
    not signed; consider signing (minisign or code signing on Windows and macOS) and
    check that a download cannot write or run anything outside its temporary folder;
  - one-line installs (`scripts/install.ps1`, `scripts/install.sh`): what they run, from
    where, with which rights; the uninstaller only removes its own files;
  - API keys: stored in the local database today (see the keychain item above); never in
    logs, crash messages or exported files;
  - untrusted input: editais, past exams and photos of written answers can carry prompt
    injection; check that the model's answers cannot trigger file, network or process
    actions, and that links opened from the UI are only `https`;
  - child processes (Piper, later llama.cpp and LiteLLM): fixed paths, no shell, arguments
    never built from user or model text;
  - local data: SQLite file and model folders in `%LOCALAPPDATA%` or the platform
    equivalent, with the user's permissions only;
  - dependencies: `cargo audit` and `cargo deny` (advisories, licenses, sources) in CI;
  - CI and releases: workflow token permissions, pinned actions, who can push tags.
- [x] Streaming AI client with silent whiteboard metadata and sentence callbacks.
- [x] Stream sentences into lesson playback before the full reply arrives (v0.17.0:
      first sentence at 2.7 s instead of 10.8 s in a live check).
- [x] Optional GPU (CUDA) build of candle; benchmark on supported hardware remains pending.
      With managed local AI (Phase 8), Whisper on the GPU shares VRAM with the model.
- [x] OCR fallback for scanned editais (vision model).
- [x] Linux/macOS native packaging scripts and CI; native execution remains unverified.
