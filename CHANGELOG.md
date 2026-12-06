# Changelog

All notable changes to Know Giver. Format based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.48.1] - 2026-12-06

### Fixed
- The update bar did not appear when GitHub's API refused the check: it allows 60
  anonymous requests an hour per internet address, and an address shared by many homes
  (common with mobile and fiber providers) runs out of them. The app now reads the
  latest version from the release page instead, and still checks the download against
  `SHA256SUMS.txt`.

## [0.48.0] - 2026-12-06

### Added
- The review screen has a *Open handout* button: the topic's handout (introduction,
  sections, key points, examples, pitfalls and summary, without the exercises) opens in
  a side panel while answering. Topics without a handout say to generate it from the
  Study plan screen. Available in all six interface languages.
- Code in the lesson chat, quiz questions, quiz explanations and review questions is
  shown in a colored monospace block. Code fenced with ``` and plain lines of code
  (ending in `{`, `}` or `;`, with the indented lines around them) are both found.

### Fixed
- Code the tutor wrote in the middle of a sentence ("EXEMPLO CODIGO: try {...} Repare:
  ...") was read aloud and shown raw in the chat. It now goes to the board and the chat
  as code; the speech before and after it is still spoken.

### Changed
- The quiz prompt, in every language, asks for code in ``` blocks.

## [0.47.6] - 2026-11-30

### Added
- The Study plan screen can group topics by week, subject or difficulty: easy, medium
  and hard. The grouping is available in all six interface languages.

## [0.47.5] - 2026-11-28

### Changed
- The lesson chat box has two lines that grow, a frame and the send button on the
  right; Enter sends and Shift+Enter starts a new line.
- The emoji button is a plain line smile, and the reaction button a small "+".
- Emoji typed in the text field are drawn as line icons (Segoe UI Symbol on Windows)
  instead of filled shapes.

### Fixed
- Choosing a microphone or sound device from the lesson's headphones button did nothing:
  the drop-downs opened inside a popup, which egui does not show. They are plain lists
  there now; Settings keeps the drop-downs.
- The chat panel widened past its column when the send-keys hint did not fit.
- Long handout titles ran under their buttons; they wrap before them now.

## [0.47.4] - 2026-11-28

### Added
- Microphone and sound can be changed during a lesson (headphones button) and in
  Settings → Microphone and sound. The recording and the tutor's voice move to the new
  device without stopping the lesson; a device that is unplugged falls back to the
  system default.
- The board keeps the whole lesson: arrows on the board page back through what was
  written. Code goes on the board in a dark panel with line numbers and syntax colors
  (`CODIGO:` lines and code blocks, which are never read aloud), and the tutor uses up to
  three visual lines per answer, almost always in programming, logic and mathematics.
- Colored emoji in the lesson chat (Twemoji) and a picker with 347 of them; other emoji
  use the system's emoji font. The voice never reads emoji.
- Reactions to the tutor's turns, as in Teams (👍 ❤️ 😂 😮 😕 🙏). The tutor gets them with
  the next message and reads the student's emoji and mood: 😕 brings another explanation.
- My study preferences: the tutor notes how the student likes to learn and reads those
  notes at the start of each lesson. The notes are a Markdown file the student can edit
  in Settings or in another app, travel with backups, and can be turned off (on by
  default). The privacy policy says so in every language; everyone agrees to the
  documents again.

### Changed
- English terms in Portuguese lessons are said by the tutor's own voice from a
  Portuguese respelling ("implementí", "istringue") and shown as written; operators are
  said in words. The separate English voice stays optional in Settings.

### Fixed
- The lesson bar stayed on step 1 when the tutor moved on without its step line; other
  ways of writing it, and the tutor's own words, now move it forward.
- Speech that was heard but came back without words (about one turn in five with
  Nemotron) is read again by another installed recognizer, and the student is told when
  it still fails instead of the lesson going quiet. The clip is kept as
  `last-unrecognized.wav`.
- In Japanese, Korean and Chinese lessons with the English voice on, the tutor was asked
  to mark every sentence as English.
- The lesson froze with a long chat: every message was searched for emoji on every frame.
  Messages without emoji are drawn as before, and the search only tries the emoji that
  start with each character.
- Opening the emoji picker closed the app.

## [0.46.0] - 2026-11-27

### Added
- Move to another computer: Settings exports the study plans, progress, handouts, photos
  of written answers and preferences to one `.kgbackup` file, and imports it on another
  computer, also from the first screen of the setup. The AI service, its key and models,
  account sessions, the cloud voice service and the handwriting-reading choice belong to
  each computer and never go into the file; after an import on a computer without an AI,
  the setup opens on the AI step with everything else filled in. An import replaces that
  computer's study after keeping a backup of it in `backups/`; file paths follow the new
  data folder, also between Windows, macOS and Linux. A backup from a newer version is
  refused.

## [0.45.1] - 2026-11-26

### Added
- Interface sounds, synthesized in the app (no sound files): a soft tick on hover and a
  different sound for each kind of button (main buttons, ordinary buttons and links,
  sidebar, boxes ticked and unticked), a chime for right and wrong quiz answers and a
  small fanfare when a quiz or lesson ends or a challenge is won. Low and rounded, on
  their own output over the tutor's voice, and silent while the microphone takes the
  student's words.
- Celebrations and motion: the quiz verdict slides in, the right answer pulses, a wrong
  one shakes, the quiz progress bar glides, and confetti falls when a quiz (60% or more)
  or a lesson ends or a challenge is won.
- Settings → Sounds and animations: sounds on or off, volume with a preview, each sound
  group on or off (hover, buttons, sidebar, boxes, answers, celebrations) and animations
  on or off, in all six languages.
- Lesson pause: ⏸ holds the tutor's voice mid-sentence without dropping the rest of the
  reply, and ▶, lit only while paused, continues from there. ■ and Esc still interrupt.

### Changed
- The student's turn waits longer before the tutor answers: 1.6 s of quiet after a
  finished sentence (was 1 s) and 1.5 s more for an unfinished one (was 0.8 s); the
  setting now goes up to 5 s. Settings saved with the old 1 s default move to 1.6 s once;
  a pause the student chose stays.

## [0.44.0] - 2026-11-26

### Added
- Korean: UI texts, AI prompts and README in Korean (한국어), and South Korea as a region
  with its own terms of use and privacy policy (under the Personal Information Protection
  Act) and its exam culture for teaching tasks (civil service exams, the 수능, 논술).
  Korean lessons are typed until a Korean voice exists, like Chinese and Japanese.
- Korean text uses the system's Hangul font (Malgun Gothic, Apple SD Gothic Neo, Noto
  Sans CJK KR) in the app and in handouts.

### Changed
- Terms of use and privacy policy dated 2026-11-25: they list South Korea; every student
  is asked to agree again.

## [0.43.1] - 2026-11-25

### Fixed
- AI key: the `OPENAI_API_KEY` from `.env` or a system variable is used only for the
  server it came with. After switching provider (for example to Z.ai), a key meant for
  another server (such as a LiteLLM one) is no longer sent and refused with "the AI
  server refused the key"; the key field stays empty until the student types one.
- Settings: Save and Discard stay in a fixed bar at the bottom of the screen, with an
  "unsaved changes" note. At the end of the long page they were easy to miss, and
  leaving without saving dropped every change.
- Settings: the note under an inherited API key names its real source, `OPENAI_API_KEY`
  in `.env` or a system variable.

### Changed
- A refused AI key (HTTP 401/403) shows the server's own message and error code, so a
  wrong key, an expired one and a blocked account can be told apart.

## [0.43.0] - 2026-11-24

### Changed
- Local handwriting OCR picks its build by the dedicated graphics card, as speech
  recognition does: CUDA on NVIDIA cards, Vulkan on AMD and Intel Arc cards, the
  processor without a dedicated card (integrated graphics no longer run it on Vulkan).
  A build that fails to start falls back to the next one and finally to the processor.
  - The CUDA build is the official llama.cpp one of the pinned version (b11960, CUDA
    13.4, about 590 MB with its libraries), pinned with checksums in `local-ai.toml`.
    It is downloaded with the OCR model only on computers with a dedicated NVIDIA card
    and its driver, and counted in the size shown; where the model was installed
    before, the OCR screen offers it on its own.
  - On laptops that list integrated graphics first, Vulkan now runs on the dedicated
    card.

## [0.42.1] - 2026-11-24

### Fixed
- Tests: the Nemotron crash test finds `false` in `/usr/bin` on macOS, so the release
  packages build again (0.42.0 was not published).

## [0.42.0] - 2026-11-24

### Added
- Speech recognition: **Nemotron 3.5** (NVIDIA Nemotron 3.5 ASR Streaming 0.6B,
  GGUF q8_0) in Settings → Voice → Speech recognition, next to Parakeet and Whisper.
  It is the default from 8 GB of memory (the minimum); below that, Parakeet stays the
  default. Recommended: 16 GB of memory and a dedicated graphics card with 4 GB.
  Settings shows which one fits the computer, and a recognizer picked there is kept.
  - The app reads the installed memory and the graphics cards from the system
    (registry on Windows, `/sys` on Linux; Macs count as having no dedicated card).
    A dedicated card needs 2 GB of its own memory: NVIDIA cards, AMD cards not named
    "… Graphics", and Intel Arc A and B cards.
  - Dedicated cards pick the build directly: CUDA on NVIDIA, Vulkan on AMD and Intel,
    with the CPU build as fallback if it fails to start. Without one, the builds are
    still timed as below.
  - README: system requirements (8 GB minimum, 16 GB and a 4 GB card recommended) and
    up-to-date badges.
  - It runs on the official NeMo-Speech.cpp server (`nemo-speech serve`, only on
    127.0.0.1) and is told the language (pt-BR) instead of guessing it, so it gets no
    Whisper second opinion. Live captions work with it too.
  - First results (17 phrases, four synthetic voices and a noisy set, two machines):
    about half of Parakeet's word errors, and "Sim / Não / Isso" no longer come out in
    English.
  - CPU or GPU, per computer: CUDA for NVIDIA GPUs (Windows and Linux x86_64; about
    500 MB, downloaded only with an NVIDIA driver installed and counted in the size
    shown before downloading), Vulkan for AMD and Intel GPUs (Windows, Linux), Metal on
    Apple silicon, and the CPU build everywhere (Intel Macs have no GPU build). A GPU
    build is used only when `nemo-speech doctor` reports a real GPU with room for the
    model and a compatible driver; one that crashed is skipped afterwards.
  - Without a dedicated card, right after installing (or on first use, for earlier
    installs) the app times each usable build on four seconds of audio and uses the
    fastest from then on; a GPU build (Metal on Apple silicon) must beat the CPU build
    by 20%.
  - Known gap: the v0.3.0 Vulkan build drops some one-word answers ("Sim" comes back
    empty) and adds no punctuation; AMD and Intel cards use it anyway.
  - The server's own warmup is off (it aborts the v0.3.0 Vulkan build); the app warms
    it up with its first request.
  - The runtime (v0.3.0) and the model are pinned with checksums in `local-ai.toml` and
    downloaded from the model list.
  - `cargo run --release -p kg-audio --example nemotron_check -- <models-dir> <wavs or
    folders>` compares Nemotron and Parakeet on the same recordings (word error rate
    against a `.txt` next to each WAV, time, peak memory, fastest build);
    `docs/nemotron-evaluation.md` has the phrases, the procedure and the results.

### Changed
- When the chosen speech recognition is not installed, Nemotron is also tried before
  voice input is turned off.

### Fixed
- Removing a model right after its speech server stopped no longer fails halfway on
  Windows with "file in use": the files are removed again for up to three seconds.
- A model archive that unpacks into a folder not created yet installs instead of
  failing after the download.

## [0.41.2] - 2026-11-23

### Fixed
- Lessons: when the tutor finishes speaking with a question, the microphone opens by
  itself for the answer, skipping the echo of its last words. Otherwise it listens only
  when you press it (or hold Space); it never listens over the explanation. With no
  answer within 30 seconds, it stops listening quietly, without the "nothing heard" notice.
- Windows installer: reinstalling no longer leaves a second desktop icon. Other desktop
  shortcuts to Know Giver (another name, the local desktop from before it moved to
  OneDrive, or a OneDrive sync copy) are removed; shortcuts to other programs are untouched.

## [0.41.0] - 2026-11-22

### Changed
- Lessons no longer stop when the student talks over the tutor, and the microphone no
  longer opens by itself when the tutor finishes: the student talks only by pressing the
  microphone (or holding Space). The settings "I can interrupt the tutor" and
  "Hands-free" are gone. The transcript and chat panel stays open for the whole lesson.
- Speech recognition keeps lessons in Portuguese: when Parakeet writes any English word,
  Whisper (told the language is Portuguese) reads the whole answer again. Without Whisper
  installed, the lesson says to download it.

## [0.40.0] - 2026-11-10

### Added
- **Cebraspe-style quizzes (Certo/Errado).** Settings → *Quiz question style* offers
  *Like the exam* (default), *Multiple choice* and *True/false (Cebraspe)*. True/false
  quizzes ask statements to judge, written by the model with a clear content error in
  the wrong ones, and keep Certo before Errado. The result also shows Cebraspe's net
  score, where each wrong answer cancels a right one. *Like the exam* asks Certo/Errado
  when the exam format read from the notice is true/false, when the plan names
  Cebraspe/CESPE, or when most of the plan's past exam questions are Certo/Errado.
  Past exam questions follow the chosen style; the multiple-choice question bank
  prepared in advance is skipped for true/false quizzes.

### Fixed
- **Voice downloads on Linux and macOS.** Piper could only be downloaded on Windows;
  elsewhere the button failed with "This is not supported on this system". The app now
  downloads the official builds for each system, checked against pinned SHA-256 sums:
  - Piper on Windows and Linux (x86_64 and aarch64);
  - sherpa-onnx v1.12.20, which runs the Kokoro voices and Parakeet, on Windows,
    Linux (x86_64 and aarch64) and macOS (Apple silicon and Intel).

  Piper's macOS archives are broken upstream, so on macOS the default voice is Kokoro,
  a saved Piper voice switches to the Kokoro voice of the same gender, and Settings
  shows "Not available on this system" instead of a button that fails. The welcome
  screen downloads the program of the chosen voice, and the lesson hint no longer
  names Piper.

## [0.39.3] - 2026-11-06

### Added
- **Trentin Software credits.** Know Giver is made by Trentin Software
  (https://trentin.software), and says so quietly:
  - handout PDFs carry a faint watermark (the Trentin Software dragon and name) in the
    middle of each page, and a small "Trentin Software · trentin.software" link in the
    footer beside the page number. The in-app reader leaves this text out of selection
    and highlights;
  - the lesson whiteboard shows the mark and name in faint chalk in its bottom corner;
  - the sidebar ends with "Made by Trentin Software", and Settings → About has the same
    link and the credit for the mark (a Font Awesome Free icon, CC BY 4.0).

## [0.39.2] - 2026-11-06

### Fixed
- Study reminders never showed up: they only counted time while the window was hidden in
  the tray. They now come whenever you are away from the app (tray, minimized or behind
  other windows) and never during a lesson, quiz or review.

### Changed
- The study reminder is now a Know Giver popup in the corner of the screen, in the app's
  look with the engraving of Thoth on a jade panel: the subjects furthest behind with
  their progress, "Study now" (opens the app), "Later" and a close button. It replaces
  the system notification.
- The time between reminders can be set in Settings, from 30 minutes to 8 hours; 3 hours
  by default.

## [0.39.1] - 2026-11-06

### Fixed
- Opening Know Giver while it is already running no longer starts a second copy with a
  second tray icon: the running copy shows its window instead. During an update on macOS
  and Linux, the new version waits for the old one to close and then takes over.
- Tray icon: a double-click opens the window; a single left or right click opens the menu.
- A second launch no longer empties the running copy's log.

### Changed
- Stickers are now called achievements in every language: conquistas (pt-BR),
  achievements (en), 実績 (ja), 成就 (zh-Hans, zh-Hant). The album family is now the collection.

## [0.39.0] - 2026-11-05

### Added
- **Mock exams (simulados).** A new screen builds a whole exam in the notice's format.
  *Read from the notice* asks the AI for the questions per subject, the time, the answer
  style (multiple choice with 2 to 5 options, or true/false), whether a wrong answer cancels
  a right one and whether there is an essay; the app keeps the reading only when its numbers
  are in the notice's text, matches subjects to the plan's, and falls back to an estimate
  from the plan's subjects. The student can adjust every number. *Generate* writes new
  questions per subject in batches of ten, three at a time, spread over the plan's topics
  and guided by past exams on the board; each question is checked in code (options, answer,
  repeats), shuffled, and a short batch is asked once more. An essay proposal comes along
  when the notice has a written test.
- **Printable PDF.** Question booklet in two columns, numbered essay sheet and an answer card
  with fixed positions and corner markers (ready for reading photos of it in 0.40), laid out
  with Typst like the handouts; every page carries the exam's code.
- **Timed sittings.** The clock runs from the start and keeps going if the student leaves
  the screen or closes the app; answers are saved as they are marked; one sitting at a time;
  sticker notices wait until it ends. On screen or answer card only, for exams taken on
  paper. Handed in after the time, the result says so.
- **Results.** Graded in code against the saved key, per subject with the notice's points
  and the wrong-cancels-right rule: right, wrong, blank, time used. Missed questions go to the
  mistakes notebook; the essay goes to Written answers to be photographed and graded; the
  answer key with explanations opens below.
- **Ten challenges for mock exams** (164 in all, in 36 families): hand in 1, 3, 5, 10 and 20,
  score 70% or more in 1, 3, 5 and 10, and 90% or more once, with their own stopwatch
  stickers.

### Changed
- The sidebar is a little tighter, so thirteen screens and the active plan fit a small
  window.

## [0.38.0] - 2026-11-05

### Added
- **Challenges and stickers: 154 to collect.** A new Achievements screen gives every study
  plan challenges in 33 families, each level worth an original sticker in the app's jade and
  engraving style: lessons and lesson days, quizzes, right answers, perfect and high scores,
  missed questions won back and a clean mistakes notebook, topics studied and the share of
  the notice, plan weeks on track, topics and subjects mastered, spoken reviews, past exams,
  handouts read, made and highlighted, and written answers (only in plans with a written
  test). Across every plan: study hours, study days, a long day of study, plans made, totals
  of lessons, quizzes, right answers and mastered topics, and the album itself. First Step,
  Comeback, Plan in Motion and Week on Track keep their own names. Each family is one line
  with its next level, the progress, "level 3 of 11" and a button to the lesson, quiz,
  review, board, handouts or written answers; Today shows the next one. The showcase has
  every sticker, grouped and filtered (all, won, locked), in colour with the date and plans
  when won and in grey with the progress until then, with the details on hover. Each family
  has its own outline and motif; the level is the rim's colour (bronze, silver, gold, jade)
  and one to three dots. Stickers come only from rules in the code over saved study, never
  from the AI, and are saved in SQLite, per plan and once for the overall ones: they
  survive restarts, earlier study is recognised on the next start (a day the history cannot
  tell is shown as such), and the notice waits for the end of a lesson or quiz, is shown
  once, and many at once become one line. No points, ranking or streaks.
  Won-back questions count only from this version: older right answers to missed questions
  were not recorded; spoken reviews are dated from now on too.
- **F11 for full screen**, and F11 again to leave it.

### Changed
- **Buttons show the hover.** Every button now lifts slightly with a firmer border and a
  jade tint under the pointer, also the filled ones, and the pointer turns into a hand;
  buttons without a frame (sidebar, close, links) show it on hover.

## [0.37.1] - 2026-11-04

### Fixed
- **Lessons on speakers no longer loop.** Without a headset the microphone heard the
  tutor's own voice and took it for the student: the tutor stopped itself or answered its
  own echo, over and over. The microphone now follows what the app is playing, learns how
  much of it comes back (almost nothing with a headset) and only counts sound clearly
  louder than that echo as the student.

## [0.37.0] - 2026-11-03

### Added
- **Sign in with an account you already have.** The first run's AI step opens on a new
  *Sign in with an account* tab, for students who pay for a chat plan and have never made
  an API key:
  - **ChatGPT** through OpenAI's official *Sign in with ChatGPT* for open-source apps
    (`kg_ai::chatgpt`): Know Giver registers under its own name, PKCE with a loopback page
    on `127.0.0.1`, the ID token checked against OpenAI's published keys, rotating refresh
    tokens refreshed one at a time, revocation on sign-out. Requests go to the Responses
    API and count toward the student's ChatGPT plan; images are supported.
  - **Claude** through Anthropic's official Claude Code program, unmodified, signed in
    with the student's own Claude Pro or Max account (`kg_ai::claude_code`). Each answer
    runs `claude -p` with no tools, no MCP servers, none of the user's Claude Code
    settings and no saved session, from an empty folder; API-key variables are removed so
    the subscription is used. When Claude Code is missing, the app installs it with
    Anthropic's official installer after the student asks.
  - **GitHub Copilot**, now in the same place and with the same sign-in panel.
  Settings → AI shows the same panel for the chosen account service.
- The Windows installer offers to install Claude Code when it is missing (never during
  updates), and the one-line installs ask the same on a first install (`KG_CLAUDE_CODE`).
- GitHub Copilot account sign-in through its supported CLI, with model listing and chat
  through the official SDK; the app does not store Copilot credentials.
- Local handwritten-answer OCR using the pinned PaddleOCR-VL 1.5 (0.9B) model and bundled
  CPU `llama-server`; Windows/Linux packages also include a Vulkan runtime for supported
  GPUs, with CPU fallback. Non-Copilot providers can instead explicitly use their vision API.
- Offline tests for OCR transcript normalization, empty/invalid model responses, model
  installation integrity checks, Copilot OAuth CLI invocation/output and transient login
  state, backend enforcement, saved OCR preferences, Vulkan device selection and CPU fallback.

### Changed
- Settings → AI picks each task's model from a menu: the service's suggestions and the
  models its account lists (loaded on their own once an account is signed in), with
  *Other model…* to type any name.
- The AI step has three tabs: *Sign in with an account* (first), *Paid (API key)* and
  *Free*. Its intro mentions both ways in. Copilot shows the GitHub logo.
- Terms of use and privacy policies (all regions and languages) describe the ChatGPT and
  Claude sign-ins, where their credentials live, the account email kept for ChatGPT and
  the random computer identifier sent to OpenAI. Legal version 2026-11-03.4 asks users to
  agree again.
- Photos stay on the device when local OCR is selected; Copilot always uses local OCR.
- When the local OCR model is installed and selected, `llama-server` now starts in the
  background with the app and stays available for image reading until the app closes.
- Native packages build and include pinned CPU runtimes everywhere and Vulkan runtimes on
  Windows/Linux. OCR uses the Vulkan device when available and retries on CPU if GPU startup
  fails; macOS remains CPU-only. Windows packages also bundle the app's Visual C++ runtime,
  llama.cpp's CRT/OpenMP dependencies and the Vulkan loader, so no separate Visual C++
  redistributable or Vulkan SDK installation is needed; a compatible GPU vendor driver is
  still required to use Vulkan.
- All five READMEs and regional terms/privacy documents now identify the bundled llama.cpp
  v0.8.0 runtime and Vulkan processing, with badges for llama.cpp, Vulkan and the account
  sign-ins.

### Fixed
- Copilot lessons work with `github-copilot-sdk` 1.0.28, which needs the CLI's sign-in folder named
  (`COPILOT_HOME` or `~/.copilot`), and a general `GH_TOKEN`/`GITHUB_TOKEN` in the
  environment no longer takes the place of the student's Copilot sign-in.
- Local handwriting OCR waited for `llama-server` to answer `/health` at all, so the first
  page after a start reached a model still loading and failed; it now waits for the model
  and shows the runtime's own error message.
- Sign in with ChatGPT sends the host ID as `urn:uuid:…`, the form OpenAI accepts.
- The local OCR server (`llama-server`) could keep running after Know Giver closed, holding
  about 800 MB of memory: when the app closed while the server was still starting, the
  worker stored it after the engine was gone. Closing now waits for that start and stops
  the server. On Windows the server also joins a job object, so Windows ends it whenever
  the app ends, even after a crash or a forced close.
- Development builds now also find the OCR runtime produced under `target/release` by the
  packaging scripts.

## [0.36.0] - 2026-11-01

### Added
- Closing the window keeps Know Giver in the system tray, with options to reopen or quit.
  The first install can optionally enable startup at login and study reminders; both are
  off by default. While the app is running in the tray, reminders appear every three hours
  when the active plan has unfinished subjects, showing progress for up to three subjects.
  Reminders can also be toggled in Settings.

## [0.35.0] - 2026-10-31

### Added
- Generated handout PDFs are kept in the app's local data folder. The handout library
  can export a copy to a location chosen by the student.

### Changed
- Generating a handout with an existing file name now creates a numbered copy instead
  of replacing the previous PDF.

## [0.34.1] - 2026-10-30

### Fixed
- The v0.34.0 release build stopped on Linux: a review test hit the default local AI
  address, failed at once and ended its session mid-test. Engine tests now talk to a
  local server that accepts connections and never answers, so no real reply arrives
  while a test runs. The app itself is unchanged from v0.34.0.

## [0.34.0] - 2026-10-30

### Added
- **Exam culture by region:** lessons, quizzes, handouts, reviews and written answers follow
  how people study for exams where the student lives (`kg_ai::ExamCulture`, from the region):
  the usual exams and boards, question formats, written-test conventions, grading scales
  and the teacher's manner. Brazil and Japan get five-option quiz questions; the others
  four. Extraction tasks (past exams, answer keys, transcripts) stay neutral, and the
  exam notice and past exams always win. "Other" regions follow the notice alone.
- **Free and paid tabs** in the first run's AI step. *Free* lists services with a free plan
  where the app is used (Gemini, Mistral, OpenRouter, Groq, NVIDIA, GitHub Models, Ollama,
  LM Studio; in mainland China Zhipu and SiliconFlow), each with the model the plan covers,
  what it does with the data (private, not used for training, may train, or unclear) and a
  link to its limits and rules. The full provider list marks services with a free plan.
- New providers: **GitHub Models** and **SiliconFlow** (mainland China).
- A test that a student whose region changed must agree to that region's terms again.

### Changed
- The update bar is taller, with the version on the left and roomier actions on the right.
- The Free tab shows each plan as a card: service, free model, what it does with the data,
  and links to its rules and to create a key, stacked instead of pushed to the right.
- The region hint says the region also sets the way of studying.

## [0.33.1] - 2026-10-30

### Added
- **Desktop shortcut:** the one-line installs ask on the first install whether to add one
  (Windows, macOS and Linux); updates keep the choice. `KG_DESKTOP_SHORTCUT=1` or `0`
  answers in advance.
- **Uninstaller in the program folder**, following each system's conventions:
  - Windows: the installer now carries publisher, support and update links, closes a
    running Know Giver before replacing files, and its uninstaller (Settings → Apps, the
    Start menu or `unins000.exe`) removes the whole program folder, including a `.env`
    with an API key. It then asks whether to delete the study data too; No is the default.
  - macOS and Linux: `uninstall.sh` ships in the package (in the app bundle's Resources on
    macOS, in `~/.local/opt/KnowGiver` on Linux). It removes the app, command, menu entry,
    icon and desktop shortcut, and asks before deleting study data.

### Changed
- The packages' read-me in the five app languages (`README.<lang>.txt`, on Windows and on
  macOS/Linux), rewritten for the first run, updates, data folders and uninstalling. The
  single Portuguese `LEIA-ME.txt` is removed on update.
- CI actions on Node.js 24: `checkout@v6`, `upload-artifact@v6`, `download-artifact@v7`.

## [0.33.0] - 2026-10-30

### Added
- **Updates:** when the app opens it asks GitHub for the latest release. A newer one shows a
  slim bar at the top with a green download button: the app downloads this system's
  package, checks it against the release's `SHA256SUMS.txt`, installs it and opens again
  (the Windows installer runs silently; macOS and Linux run the install script). "Not now"
  hides it until the next start; Settings → About and updates turns the check off.
- **One-line installs** in every README: `irm …/install.ps1 | iex` on Windows and
  `curl -fsSL …/install.sh | bash` on macOS (Apple silicon) and Linux (x86_64). They install
  for the current user without administrator rights and keep study data.
- **Releases:** a version tag now publishes a GitHub release with the Windows installer and
  zip, the macOS and Linux packages and their checksums, under fixed names; notes come from
  this changelog. The Windows build installs Inno Setup when the runner lacks it.
- The GitHub mark next to the version in the sidebar, and in Settings → About and updates,
  links to the source code.

### Changed
- Terms of use and privacy policy (2026-10-31, every language): GitHub is listed for the
  update check (your IP address and the app version) and the update download. Everyone is
  asked to agree again.
- The silent Windows install opens the app afterwards.

## [0.32.1] - 2026-10-30

### Fixed
- Highlights in Chinese and Japanese handouts no longer get a space where a line breaks
  (the text in the highlight list read "短语 ，剩下的").
- A test of past exams sent with their answer key failed on Linux runners (the key's
  worker finished inside the same `poll`), which failed the v0.31.2 package build.

### Changed
- README screenshots in each README's own language: Japanese and Chinese now show the
  lesson, exam notice, whiteboard, reader, written answers, today, exam board and tour in
  their language, and the Portuguese README its own whiteboard. The screenshot tests
  render every screen in all five languages, with demo content written for each.
- README badges: the stack (Rust, egui, SQLite, Typst, Whisper and Parakeet, Piper and
  Kokoro, OpenAI-compatible AI), one badge per system (Windows, macOS, Linux) with its
  icon, the license with its icon, the latest version, the five languages and the
  package build.

## [0.32.0] - 2026-10-30

### Added
- **Japanese, Simplified Chinese and Traditional Chinese:**
  - the whole interface;
  - every AI prompt (the app's line markers and JSON keys unchanged);
  - teachers with their own names: 遥, 莉子, 涼, 修 in Japanese; 何静, 李悦, 任浩, 欧阳文
    in Simplified Chinese; 何靜, 李悅, 任浩, 歐陽文 in Traditional Chinese;
  - READMEs in each language (`README.ja.md`, `README.zh-Hans.md`, `README.zh-Hant.md`),
    with a language switch on all five.
- **Chinese and Japanese text** uses the system's fonts for each script (Yu Gothic,
  Microsoft YaHei/JhengHei, Hiragino/PingFang, Noto Sans CJK), the UI language's script
  first. Handouts in these languages embed the same fonts.
- **Country or region in the terms step.** The terms follow the region's law:
  - Brazil (LGPD) in Portuguese;
  - Japan (APPI, Consumer Contract Act) in Japanese;
  - Taiwan (Personal Data Protection Act, Consumer Protection Act) and Hong Kong (PDPO,
    Control of Exemption Clauses Ordinance) in Traditional Chinese;
  - Singapore (PDPA, Unfair Contract Terms Act) in Simplified Chinese, the English version
    prevailing;
  - an international English version with a section per region (US, EU, UK, Brazil,
    Japan, Taiwan, Hong Kong, Singapore).
- **Partner Access Terms**, in all five languages: outside those regions the app is not
  offered to the public, only to partners authorized in writing. The text names no
  country.
- Settings show the region, with **Change country or region**.
- **Mainland China** in the region list, always as authorized partners only (Partner
  Access Terms).
  - The AI list there shows only services that serve mainland China: Zhipu BigModel,
    Alibaba Bailian (Qwen), DeepSeek, Moonshot Kimi, Baidu Qianfan, Tencent Hunyuan, Volcano
    Engine Ark (Doubao), and local servers.
  - Qwen Max on Bailian takes Claude's place as the most accurate pick, and Zhipu takes
    Z.ai's as best value.
- The region is chosen in the first step, with the language, so the AI step can list the
  services available there.

### Changed
- Terms version 2026-10-30: everyone agrees again, choosing a region. Returning students
  keep their name, teacher and AI settings and go straight to the terms.
- Chinese and Japanese lessons are typed for now. Local voices and speech recognition are
  Portuguese/English only, so they are off in these languages, with a notice; a cloud
  voice still works.


### Changed
- In English, the teachers are Helen, Lucy, Richard and Oliver (same initial and portrait
  as Helena, Lia, Rafael and Otávio). The tutor introduces itself with the name in the
  lesson's language.

### Fixed
- Terms of use and privacy policy wrapped unevenly: each source line of a list item
  showed as its own line, and the first line could run past the edge. Paragraphs and list
  items are now joined and wrap to the width, with the bullet's indent.

## [0.31.1] - 2026-10-29

### Fixed
- "Create a key" and "Prices and details" did not open the browser:
  - the links on the recommended cards were covered by the card's own click area;
  - links now open through the system (`rundll32` on Windows, `open` on macOS,
    `xdg-open` on Linux), like PDFs do.

## [0.31.0] - 2026-10-29

### Added
- **Required first run.** Before anything else opens, the student:
  - picks a language;
  - types a name;
  - picks a teacher;
  - connects an AI service;
  - agrees to the terms.
  
  Existing installs go through it once. Plans, progress and materials are kept; only these
  choices start blank.
- **AI provider list**, grouped and with logos:
  - recommended: Z.ai (best value) and Anthropic Claude (most accurate);
  - AI labs: OpenAI, Google Gemini, DeepSeek, Mistral, xAI, Alibaba Qwen, Moonshot Kimi,
    Maritaca Sabiá, Cohere, Perplexity;
  - platforms: OpenRouter, Groq, Together, Fireworks, Cerebras, NVIDIA NIM;
  - local: Ollama, LM Studio;
  - any OpenAI-compatible server.
  
  Each comes with suggested models and links to create a key and see prices. Logos come
  from Simple Icons (CC0); providers without one get a monogram.
  - **Load my models** asks the service which models the key can use, and any model name
    can be typed.
  - One model is set for every task, plus a vision model when the provider has one.
- **Settings:** the same provider picker; terms and privacy, with the date you agreed; and
  **Take the tour again**.
- **Guided tour** after the setup: each screen opens with its sidebar entry marked and a
  short explanation.
- **Terms of Use and Privacy Policy** (`docs/legal/`): Portuguese under the LGPD; English
  for the US, UK and EU. Both say the AI can make mistakes and that quality depends on
  the limits of the chosen model. They are shown in the app, and a new version asks for
  agreement again.
- `SECURITY.md`: how to report a vulnerability, what is in scope and the known
  limitations (downloads without checksums, API key stored in plain text, the local
  speech server without authentication).
- README in Brazilian Portuguese (`README.pt-BR.md`) with a language switch on both, and
  screenshots of v0.30.1 in English and Portuguese.

### Changed
- Requests leave out fields some services refuse:
  - no `temperature` for Claude and GPT-5 models (they reject values below 1);
  - `max_completion_tokens` instead of `max_tokens` on OpenAI.
- Dual license: Know Giver is now available under `MIT OR Apache-2.0`
  (`LICENSE-MIT`, `LICENSE-APACHE`).
- The welcome screen keeps only the voice models and the first notice; the name and the
  AI moved to the setup.

## [0.30.1] - 2026-10-29

### Fixed
- Reading handwritten pages could fail with "unexpected format" on dense pages: the
  vision model spent its whole answer budget reasoning. Vision requests now ask for
  short reasoning (with "Fast responses" on) and have twice the room for the answer.
- An answer cut by the token limit now says so instead of "unexpected format".
- A photo of two pages side by side (an open notebook) is read left page first.

## [0.30.0] - 2026-10-29

### Added
- Prompts in English: `crates/ai/prompts/en/` mirrors `crates/ai/prompts/pt/`. With the app
  in English, every AI task (plans, lessons, quizzes, reviews, handouts, past exams,
  written answers) uses the English prompts and instructions and answers in English; in
  Portuguese nothing changes and cached handouts stay valid. In English lessons with an
  English voice set, the tutor's whole reply is read by that voice.
- AI examples take `KG_PROMPT_LANG=en` (or `pt`, the default).

## [0.29.0] - 2026-10-29

### Added
- Written answers ("Discursivas"): offered only when the plan's notice describes an essay
  or a discursive test, for the kinds it describes (argumentative essay, technical
  discursive question, case study).
  - Prompts from the plan's topics (picked, or suggested from lessons, quiz mistakes and
    earlier grades). Criteria and points are shown before writing: from the notice only
    when the passage defining them is found in it, typed by the student, or Know Giver's
    generic ones (never the ENEM grid). Line and time limits come from the student or
    the notice. The answer outline stays hidden until a grade.
  - Handwritten pages as JPEG or PNG photos (up to 8), checked by content and size, with
    the original kept and a bounded copy for the model. Pages can be enlarged, rotated,
    reordered, replaced and removed. Dark, overexposed, blurry, low-contrast or
    low-resolution photos are flagged; a page the model says is cut or unreadable asks
    for a new photo with no grade.
  - Transcription by the configured vision model only (no fallback to a text model),
    keeping spelling and errors, page and line, uncertain (`[?…?]`), illegible and
    crossed-out passages. Photo and transcript side by side to fix misreadings; the
    model's reading, the confirmed text and the edits are stored apart. Rewriting the
    answer is saved as a new attempt.
  - Formative, AI-estimated grade per criterion with the total summed in code; quotes
    checked against the text (page and line located again, invented ones dropped);
    strengths, problems with suggestions, three priorities and plan topics to review
    (suggestions only, the schedule does not change). Too much uncertain text leaves the
    grade pending.
  - History: new attempts keep earlier ones; scores by criterion only across attempts
    graded on the same rubric, with a warning when models or prompt versions differ;
    photo-reading problems apart from writing, content and structure; recurring
    difficulties with examples verified in the attempts.
  - Model, prompt version, rubric and dates are stored with each result. Processing
    states are saved; work interrupted by closing the app can be run again, repeated
    clicks start one run, and late results never reach another attempt.
  - "Test image reading" in the area checks that the vision model really reads images.
- Re-read notice: a saved plan's notice can be read again from a new or amended PDF
  (Edital screen, or Written answers when no written test was found). Only the notice
  text changes; topics, progress, handouts and written answers stay, so a finished plan
  gets the written-answers area without being made again.
- Points with decimals use a decimal comma in Portuguese ("14,5").

### Changed
- README privacy notes: photos of handwritten pages go to the configured vision model.

## [0.28.2] - 2026-10-29

### Changed
- New app icon: the owner's sharper tile of Thoth under the crescent moon, used by the
  window, the Windows executable, the sidebar, the cover plates and the README.

## [0.28.1] - 2026-10-29

### Added
- The sidebar shows the app version under its name.

### Fixed
- An answer that speech recognition heard in another alphabet (Portuguese read as
  Russian, for example) is transcribed again by Whisper, which is told the language.

## [0.28.0] - 2026-10-29

### Added
- Mistakes notebook: quiz questions answered wrong are kept per topic. They open the
  topic's next quiz, the teacher goes over them in lessons, reviews ask about them,
  and a right answer takes them out. The Quiz screen lists them by topic, with
  "Retry mistakes" (a quiz of only those questions, not counted as a review).
- Continue a lesson: one ended or closed before the teacher finished is kept with its
  conversation, plan step and board. "Continue lesson" picks it up (the teacher
  recaps in a sentence and goes on); "Start over" drops it. It counts as study for
  the day, not as a lesson taken.
- Lesson recap: a taken lesson keeps its plan, board and the teacher's closing words.
  "Look back" (Rever aula) shows them, with "Retake lesson" and the quiz.
- Spoken reviews: three questions per review, each on a different point (past
  mistakes first), read aloud in the teacher's voice, answered by typing or speaking.
  The grade suggested is the average; a review can be graded early.
- English passages in an English voice: pick Heart, Michael (US), Emma or George (UK)
  in Settings. The teacher marks English and only those passages change voice; they
  come from the Kokoro model already installed.
- Past exams with a separate answer key: adding an exam asks whether the key is
  another file, then reads both.

### Changed
- Kokoro stays loaded while the app runs (through the sherpa-onnx library it ships
  with): a sentence takes 1.2–2.3 s instead of 4–5 s. If the library cannot load,
  the program is used as before.
- A taken lesson's button is "Look back"; an unfinished one shows "Continue lesson".
- The tagline is "For any exam": Know Giver is not only for public exams.

### Fixed
- Long topic titles and many chips no longer overlap in the plan.

## [0.27.1] - 2026-10-29

### Fixed
- A lesson the teacher closed counts right away, even if the app is closed without
  pressing End; before, it was lost.
- A taken lesson shows as taken: a green tick in Today and in the plan, a "Retake
  lesson" button, and it no longer comes back as the next step or a lesson
  suggestion. Retaking it keeps it taken.
- The lesson count in Progress goes up as lessons are taken, not only after a restart.

## [0.27.0] - 2026-10-29

### Changed
- Lessons teach the handout, not just its headings: each step gets the key points
  of its sections (and the exam pitfalls at the end), and the teacher moves on only
  after covering them and a check question. Every section is taught; short ones are
  grouped instead of the plan stopping at five.
- Lessons cover what the quiz will ask: the teacher gets the topic's quiz questions
  (exam and prepared ones, without answers) and explains each subject along the way.

### Added
- Settings → Lesson length: Quick (up to 3 steps), Normal (up to 5, default) or
  Full (one step per handout section, up to 8, with examples and more questions).
- Reader navigation: previous and next page, type a page number, Page Up / Page Down,
  Home and End, and a Contents tab with every topic and section.
- Reader: drag the page to move it (Move tool, or drag away from text), and click the
  mouse wheel to scroll on its own, faster the farther the mouse goes from the mark.
- Reader: remove a highlight right from the side list.

## [0.26.2] - 2026-10-29

### Fixed
- Linux package: the build failed copying the old `logo.svg`, removed with the new
  icon; the tarball now ships `know-giver.png` (512×512) for the `.desktop` entry.
- Long answers are no longer cut off: the turn ended after 0.45 s of quiet
  whenever the live caption had a full stop, and the speech recognizer puts one
  on almost everything. The wait is now 1 s after a sentence and 1.8 s without
  one, and adjustable.
- Quiet microphones: speech counts from level 0.0025 (was 0.005). Soft syllables
  of a quiet voice were taken for silence, which ended turns early and dropped
  sounds from words.
- Portuguese heard as English words ("Ah now legal.") gets a Whisper second
  opinion instead of being sent to the tutor as is.

### Added
- Settings → Voice: "Pause before the tutor answers" (0.5–3 s).

## [0.26.1] - 2026-10-28

### Fixed
- Lesson captions follow the voice: a sentence appears when it starts playing,
  not when the AI writes it, so slower voices (Kokoro) no longer run behind
  the text. If the voice fails, the rest of the reply still appears as text.

### Changed
- Kokoro voices use up to four threads (was two), about a fifth faster per
  sentence.

## [0.26.0] - 2026-10-28

### Added
- Handouts open inside the app (new Handouts screen): continuous pages with
  zoom, drawn by Typst exactly as the PDF. Drag over text to highlight it in one
  of four colors, click a highlight to add a note or remove it, and jump to any
  highlight from the side list. The app remembers the page you were on and which
  pages you read, shows the progress of every handout, and saves a PDF with your
  highlights on it. A finished handout opens there instead of in another program.
- Lessons have a plan: three to five steps plus a final review, from the topic's
  handout or written by the teacher at the start. The lesson shows "Step 2 of 5"
  with the plan, and ends after the review with a card offering the quiz.
- Handout pictures: each topic opens with a picture, and the writer may ask for
  up to two more in its sections (Wikipedia, cached, off with pictures off).

### Changed
- Handout exercises are cards with lettered options, and the answer key has its
  own band, a quick answer grid and the right letters highlighted.

## [0.25.0] - 2026-10-28

### Removed
- Thoth as a teacher: only the four human teachers remain. Settings that had
  him pick a teacher matching the voice.

### Fixed
- Talking in a lesson flows better. The microphone stays open for the whole
  lesson instead of being reopened for every turn, which froze the screen for a
  moment and lost the first words; the student's turn starts the moment the tutor
  stops.
- Soft voices are heard: speech counts from a lower level, and recordings are
  made louder and their long pauses shortened before recognition. A quiet
  "Nada... nada." used to come out empty.
- Answers Parakeet heard as English ("Not that") get Whisper's second opinion,
  which is now about three times faster on short answers (it no longer repeats
  itself until the window ends).
- Hands-free waits 30 seconds for an answer instead of 12, and a cough or noise
  no longer ends the listening.

### Changed
- New app icon: the owner's engraving of Thoth as a baboon under the crescent
  moon, on a jade tile with rounded corners (`tools/icon.py`). It is the window
  and file icon, the sidebar logo and the cover art; the old ibis marks are gone.
- README in the style of the LightCraft one, with screenshots.
- The app writes its log to `know-giver.log` in the data folder.

## [0.24.0] - 2026-10-28

### Added
- Editais with several roles (cargos): the app finds them ("CARGO 2: …", also
  wrapped onto the next line) and asks which one you are applying for before
  building the plan. Only the chosen role's specific syllabus is sent to the model,
  together with the shared subjects; the other roles' specific sections are left
  out. When an edital does not number its roles, the model lists them and only
  names found in the text are offered. Plans made before picked a role on their
  own: import the edital again to choose.
- Teachers: Helena, Lia, Rafael, Otávio and Thoth (Settings › Who teaches). Ink
  portraits on a paper card replace the drawn character: they breathe, blink, lean
  in and nod while listening, show a thought bubble while thinking, and the mouth
  follows the voice. Picking a teacher picks the matching voice when it is
  installed. The tutor uses the teacher's name and speaks of itself in the right
  gender.
- More female voices: Dii (Piper, Brazilian Portuguese, OpenVoiceOS, CC BY-NC-ND),
  and Sara, Heart and Emma from the Kokoro bundle already used for Dora, reading
  Portuguese with a light accent.
- Richer whiteboard: besides key points, formulas and diagrams the tutor can write
  tables, timelines, mind maps, "on the exam" tips and worked examples, and show
  pictures from Portuguese Wikipedia (the lesson opens with one of the topic when
  it exists). Only the search term is sent; pictures are cached on disk. Turn it
  off in Settings › Voice.

### Removed
- The teacher style option (classic / simple); the teacher is now a person you
  choose.

## [0.23.0] - 2026-10-28

### Added
- "What should we call you?" (Settings › You, and on the welcome screen). The tutor
  uses the name now and then in lessons (greeting, praise, getting attention), and
  Today greets you by name. The name is not part of the handout cache.
- A black-and-white engraving of Thoth, god of writing and knowledge, used like the
  animal engraving on a programming book cover: on the welcome screen, on Today, and
  as a small plate at the bottom of the sidebar when there is room.

### Changed
- New look, same colors: minimal and brutalist, in the spirit of programming book
  covers. Square corners everywhere, black rules under titles, cards with a black
  frame and a hard offset shadow, primary buttons with a black outline, IBM Plex Mono
  for titles, labels and the wordmark (Inter stays for running text). Today and the
  welcome screen open with a "cover": accent band, series label, large title, rule,
  and the engraving.
- New logo: Thoth's ibis head under the lunar disc and crescent, in a square (light
  ibis on ink; inverted for dark backgrounds). The Windows icon was regenerated.
- Whiteboard text uses Inter SemiBold so it fits the board.

## [0.22.0] - 2026-10-28

### Changed
- End of turn follows the live caption instead of microphone loudness: the turn ends
  when the caption has not changed for 0.45 s of recorded audio after a finished
  sentence, or 1.2 s otherwise. Room noise, breathing or automatic gain no longer keep
  the app "listening" after the student stops. The loudness rule stays as a second
  path. Captions refresh every 0.25 s of new audio.
- The caption becomes the transcript as soon as it has been stable for 0.3 s, also for
  one-word answers when the word is a usual Portuguese answer ("sim", "não", "isso",
  "entendi"…); only other single words ("Okay", "No") still go to Whisper.
- Room noise measured in one recording is reused by the next ones and by the open
  microphone while the tutor speaks.
- Tutor prompt: start with a very short sentence (two to six words) and do not open
  with "Certo", "Entendi", "Ok", "Tá" or "Hum".
- Logs "end of turn" and "first tutor sentence" with timings, to tune the pauses.

### Added
- The tutor reacts right away: a short "Hum.", "Entendi.", "Hum, tá." or "Tá." in its
  own voice (made when the lesson starts) plays as soon as the student finishes, while
  the answer is written (Settings, on by default). The open microphone ignores it.

## [0.21.0] - 2026-10-28

### Added
- Interrupt the tutor: the microphone stays open while the tutor thinks and speaks
  (Settings › "I can interrupt the tutor…", on by default, needs Parakeet). Every 0.6 s
  of new sound, the last 2 s are transcribed; when at least two meaningful words are
  mostly not in what the tutor is saying (on screen or as spoken: "art. 5º" is
  "artigo quinto"), it is the student: the tutor stops and the turn starts from there.
  The tutor's own voice from the speakers is recognized as echo and ignored.
- Keep talking while the tutor thinks: if the student goes on after the turn ended,
  the reply being prepared is dropped and the same turn continues ("…" plus the new
  words), and the wait after a finished sentence grows by 0.25 s for the rest of the
  lesson (up to 1.4 s).

### Changed
- Piper stays running between sentences (JSON lines in, one WAV per sentence out):
  0.08–0.13 s per sentence instead of about 0.6 s, and it is started when the lesson
  opens. Falls back to one process per sentence if that fails.
- A turn ends 0.55 s after a finished sentence (was 0.7 s), now that being cut off is
  recoverable.

### Fixed
- Stopping the tutor while its reply was still arriving no longer makes it read the
  whole reply again when the reply completes; the rest of an interrupted reply is
  ignored.

## [0.20.0] - 2026-10-28

### Added
- Parakeet speech recognition (NVIDIA Parakeet TDT 0.6B v3, about 490 MB) as the
  default recognizer. The pinned sherpa-onnx runtime runs it as a local server that
  keeps the model loaded: about 0.3 s per answer on CPU, against 4.7 s for Whisper small
  on the same 4-second recording. Audio stays on 127.0.0.1.
- Live captions in lessons: what the student says appears under the teacher as they
  speak, refreshed every 0.4 s of new audio.
- A turn ends 0.7 s after a finished sentence (1.4 s otherwise), and the live caption
  becomes the transcript directly, so the tutor starts answering about 3 s after the
  student stops instead of about 8.5 s.
- One-word answers ("sim", "não"), where Parakeet sometimes picks the wrong language,
  are double-checked by Whisper with a short window (under a second) when Whisper is
  installed.

### Changed
- Settings › Speech recognition lists Parakeet and the Whisper models; the recognizer
  falls back to whichever is installed. Downloading Parakeet also installs the
  sherpa-onnx runtime.
- The microphone learns the room noise from the median level of the first half second,
  so answering right away no longer raises the speech threshold.

## [0.19.1] - 2026-10-28

### Fixed
- "Prepare everything" no longer loses topics to the AI server's rate limit. Requests
  share one pacer: when the server answers "too many requests", every worker pauses
  together (honouring `Retry-After`), fewer requests run at once, and the pace grows
  back after a run of successes. The rejected request is retried on its own, so a
  handout is not rewritten from scratch. Topics that still fail get one more pass, one
  at a time, at the end. The plan screen says when the server asked for a pause.

## [0.19.0] - 2026-10-28

### Added
- Prepare a whole plan at once. When creating a plan, "Prepare handouts and quizzes for
  every topic now" (on by default) writes, in the background, each topic's reviewed
  handout and a bank of 10 quiz questions, then saves the full plan PDF to
  Documents › Know Giver. Existing plans get "Prepare everything now" on the Plan
  screen; it only writes what is missing, so it also resumes after a restart or retries
  failed topics. Busy or unreachable servers are retried twice before a topic is
  counted as failed.
- Quizzes draw from the prepared question bank first (after real past-exam questions),
  so they start instantly; the model only writes what is still missing.
- A "working on it" panel for long jobs: the teacher thinking, what is being written
  right now, progress with a time estimate, "this can take a while", and a study tip
  that changes every few seconds. Shown while the plan is generated and while content
  is prepared; the Plan item in the sidebar shows the topic count meanwhile.

### Changed
- Plan PDFs and single handouts share the same writing and rendering code; database
  migration adds the `quiz_banks` table.

## [0.18.0] - 2026-10-28

### Fixed
- Kokoro voices failed every synthesis on Windows: the model folder was passed as a
  `\\?\` path, and sherpa-onnx appends `/phontab` with a forward slash, which such
  paths reject. The folder is now passed as a plain absolute path.
- GLM 4.x models ignored `reasoning_effort: "low"` and reasoned at length before
  answering; a handout on `glm-4.7-flash` took 264 s just to write. Fast responses now
  send `thinking: {"type": "disabled"}` to GLM 4.x (GLM 5.x rejects it and keeps
  `reasoning_effort`).
- Short spoken answers were misheard: Whisper turned a lone "sim" into video-ending
  phrases such as "Tchau!" or "Até a próxima!". Whisper is now given the tutor's last
  words as context, and a transcript that is only such a phrase is dropped so the
  student is asked to repeat instead of the tutor answering "Tchau!".

### Changed
- Handout review returns only its corrections (exact excerpt → fixed text, answer key
  changes, removed exercises) instead of rewriting the whole handout: the review step
  went from about 53 s to 17–33 s per handout, with the same kind of fixes (18 over 4
  topics, 1 of 19 exercises dropped).
- Quizzes of 4 or more questions are written as two parallel requests with different
  focus (rules and definitions; exceptions and applied cases), then de-duplicated.

### Added
- The latest lesson recording is saved as `last-recording.wav` in the data folder, to
  check a bad transcription against what the microphone captured.
- `quiz_check` example (quiz generation time); `stt_check` takes `KG_STT_CONTEXT`.

## [0.17.0] - 2026-10-28

### Added
- The tutor starts speaking while its answer is still arriving. Each complete sentence
  from the streamed reply goes straight to a speech queue and to the live captions; the
  final reply then replaces the captions and fills the whiteboard. In a live check the
  first sentence arrived after 2.7 s, against 10.8 s for the full reply that the voice
  used to wait for.
- Piper voice tuning in Settings: intonation expressiveness (`--noise_scale`) and rhythm
  variation (`--noise_w`), to adjust by ear with "Listen to a sample".
- Optional exercise verifier model (`MODEL_VERIFIER`, or Settings) for the blind solve of
  handout exercises; empty uses the correction model.
- `stream_check` example (first-sentence latency) and a multi-topic `handout_check`
  that reports corrections and dropped exercises.

### Measured
- Handout review over 4 topics in 3 subjects: 24 content corrections, 1 of 20 exercises
  dropped by the blind solve (5%). The reviewer also occasionally introduces small
  errors of its own (for example a misspelling), see ROADMAP.

## [0.16.0] - 2026-10-28

### Added
- Handout review pass. After a handout is written, the correction model reviews it
  against the edital excerpt and fixes or removes wrong statements, incoherent examples
  and broken exercises, without adding new content. Each exercise is then solved again
  without its answer key; exercises whose independent answer differs from the key are
  dropped.
- `handout_check` example: writes and reviews a handout on a topic where unreviewed
  handouts had wrong keys. In a live run on crase it made 7 corrections (including a
  contradictory rule about "à uma hora") and dropped 1 of 5 exercises.

### Changed
- Cached handouts written before the review pass are treated as stale, because the
  cache fingerprint now covers all three handout prompts.
- Writing a handout takes about twice as long (two extra model calls per topic).

## [0.15.2] - 2026-10-27

### Fixed
- Local Kokoro on Windows. The pinned sherpa-onnx executable reads command-line
  text in the active code page, which dropped accented Portuguese. The app now
  launches a sibling copy whose manifest requests UTF-8, and Dora, Alex and Santa
  can be installed and selected. Piper remains the default until a listening test.

### Changed
- README lists project contributors separately from font and icon credits.

## [0.15.1] - 2026-10-28

### Fixed
- Two clippy lints in the audio crate (`as_chunks` for Piper PCM decoding,
  `is_multiple_of` for WAV channel checks) that failed `-D warnings` on Rust 1.99.

## [0.15.0] - 2026-10-27

### Added
- Reuse previously imported board documents in another plan, preserving original
  questions/answers while classifying relevance against the destination syllabus.
- Opt-in scanned PDF OCR using `MODEL_VISION`, with local pure Rust page rasterization
  and an explicit notice before sending page images to the configured AI service.
- Daily active study time in Today, persisted in SQLite; pauses for unfocused windows,
  inactivity and suspend gaps, with calendar-day rollover.
- Whiteboard formulas and small flow diagrams, two avatar styles, voice-matched avatar,
  a dark logo variant and vector illustrations in empty states.
- Installed-voice gender filtering, sample playback/cancel, speed and pitch controls.
- Optional OpenAI-compatible speech service, off by default, with a text-sharing notice.
- Experimental Kokoro synthesis/model management with cancellable child processes.
- Streaming tutor client with SSE parsing and sentence callbacks; connecting it to
  the lesson speech queue remains pending.
- Optional CUDA Whisper build; Linux/macOS packaging scripts and native package CI.
- OpenAI Codex credit linked to Contributors in the README.

### Fixed
- Declared Rust minimum updated to 1.95 to match the existing desktop dependency.
- Voice child processes are stopped on cancellation, with bounded output and timeout.
- Model archives are installed through staging directories; incomplete Kokoro bundles
  are not treated as installed.

### Known limitations
- Local Kokoro is unavailable on Windows: the pinned sherpa executable crashes on
  accented UTF-8 arguments. The picker excludes it; Piper remains the local default.
- Live handout review stayed within the supplied syllabus but found factual/answer
  errors. Automatic factual correction remains pending; generated text needs review.
- CUDA hardware, native Linux/macOS packages, installer execution and the physical
  microphone loop were not validated in this release. See `docs/validation-v0.15.md`.

## [0.14.0] - 2026-10-27

### Added
- Kokoro listening evaluation example: nine Portuguese samples across Dora, Alex and
  Santa, with normalized text, process logs and cold-start timings. Uses locally
  supplied sherpa-onnx v1.12.20 and Kokoro v1.0 files; no automatic download or app
  voice selection yet. Setup and acceptance checks in `docs/kokoro-evaluation.md`.
- Handout requests include the original plan's syllabus-aware edital excerpt as
  reference data. Prompts constrain board material to that scope and reject document
  instructions. Empty edital context is rejected before a model call.

### Fixed
- Handout cache reuse now requires identical edital, exam, subject, topic, board
  reference and prompt. Legacy or changed-source entries are regenerated on the next
  export; unchanged entries still avoid model calls. Existing exported PDFs are kept.
- Cached-handout counts refresh after board changes and clear when no plan is active.
- Roadmap handoff reflects the integrated main branch and remaining validation work.

## [0.13.0] - 2026-10-27

### Added
- "Today" screen, where the app opens: greeting, study streak, reviews due, plan
  progress and week, one "next step" (reviews first, then the next lesson of the week)
  and the topics of the current week.
- First-run welcome with three steps: connect the AI (with connection test), download the
  voice models (one click, with progress), upload the edital. Shown only while there is no
  plan and it was never closed.
- Study activity per day (SQLite migration 4) for streaks; lessons, quizzes and reviews
  count. Milestones shown once: 3, 7, 14 and 30 days in a row; 25, 50, 75 and 100% of
  the plan.
- Empty states with an icon, one sentence and one action (Today, Plan, Quiz, Progress).
- Short fade when the screen changes; toasts fade in and out.
- Icons on the handout, export and toast close buttons.

## [0.12.0] - 2026-10-27

### Added
- Lessons look like a video call instead of a chat: a stage with the teacher, captions
  of the latest line, a name tag with the lesson phase, the student's tile with a live
  microphone meter, and a control bar (talk, interrupt, captions, transcript, end).
- Animated teacher drawn in code: breathes and blinks when idle, looks at the student and
  nods while listening, looks up with a thought bubble while thinking, and moves the
  mouth with the loudness of the voice being played.
- Whiteboard: with each answer the tutor writes one to three key points
  ("QUADRO: a | b" line, not spoken), which appear letter by letter.
- Transcript and typed chat in a side panel that can be closed.
- Keyboard: hold Space to talk, Esc interrupts the tutor.
- Playback measures the loudness of what is being heard, for lip-sync.

### Changed
- The microphone orb is replaced by the meeting controls.

## [0.11.0] - 2026-10-27

### Added
- Logo: an open book inside a speech bubble (study plus conversation), teal with a warm
  amber accent, as SVG (`crates/ui/assets/logo.svg`). The window icon and the
  executable icon are rendered from it.
- Fonts embedded in the app (SIL Open Font License): Literata for headings and the
  wordmark, Inter for text, with egui's fonts kept as fallbacks.
- Icons in the navigation (Lucide, ISC license), tinted to match the theme.
- Amber highlight color for counts and milestones.

### Changed
- Sidebar with the logo and wordmark; the selected screen shows its icon in the accent
  color and a semibold label.
- Progress bars are easier to see.
- Long topic titles on the Plan screen are cut with an ellipsis (full title on hover)
  instead of running under the chips.

## [0.10.0] - 2026-10-27

### Added
- Exam board material ("Banca" screen): upload past exams and board handouts as PDF.
  The AI extracts every question (multiple choice or Certo/Errado items) or summarizes
  each passage, and checks it against the plan's topics.
- Relevance filter: each item gets a topic and a level (relevant, partial, out of scope)
  with a short reason. Out-of-scope items (other roles, subjects not in the edital) are
  kept but never used; the student can move any item in or out by hand.
- Answer keys: attach the gabarito to an imported exam; answers are matched by question
  number (letters, or C/E for Certo/Errado).
- Quizzes start with real past exam questions on the topic and generate only the rest;
  a quiz made only of real questions needs no model call. Real questions are marked.
- Tutor, quiz, review and handout prompts receive the board's material on the topic.
- Plan screen shows how many past exam questions cover each topic.
- SQLite migration 3 (board documents, questions, excerpts).
- `board_check` example: edital → plan → past exam → answer key → quiz, against the real
  endpoint. Tested with a real Cebraspe exam: 50 questions read, 31 used, 19 set aside
  with the right reasons, answer key applied to 48.

### Changed
- `pdf_extract` warnings are hidden from the default log.

## [0.9.0] - 2026-10-27

### Added
- Study handouts (apostilas) as PDF: the AI writes each topic as an introduction,
  sections with key points, examples, exam pitfalls, a summary and five exercises with a
  commented answer key.
- New `kg-handout` crate: renders handouts with Typst as a library (pure Rust, fonts
  embedded), with cover, table of contents, numbered sections and page headers. Content
  goes to the template as JSON, so model output is never read as markup.
- Plan screen: handout per topic, per subject or for the whole plan, with progress and
  cancel; right-click writes a topic again. The PDF opens when it is ready.
- Written topics are cached in SQLite (migration 2), so exporting again costs no AI calls.
  Up to three topics are written at the same time.
- Optional handout model (`MODEL_HANDOUT`, or Settings); empty means the plan model.
- Exercise options are shuffled, like quiz options.

## [0.8.0] - 2026-10-27

### Added
- Speech text normalization for Brazilian Portuguese before synthesis: legal
  abbreviations ("art. 5º, § 2º, da CF/88" → "artigo quinto, parágrafo segundo, da
  Constituição Federal de 1988"), law numbers and years ("Lei nº 8.112/90" → "Lei número
  8112 de 1990"), ordinals, dates, roman numerals after "inciso"/"título", percentages,
  money, brackets and dashes.
- Softer playback: gentle low-pass against harsh sibilants, equal loudness for every
  chunk, fades against clicks and a short pause between chunks.

### Changed
- Piper pauses between sentences (`--sentence_silence 0.25`).
- Default speech speed slightly slower (0.95).
- Tutor prompt asks for spoken style: short sentences, natural connectors, no
  parentheses, abbreviations written out.
- `voice_check` example speaks a legal sentence and can save the result as WAV.

## [0.7.1] - 2026-10-27

### Added
- Roadmap phase 5: optional upload of past exams and board material, with a relevance
  filter against the edital, and written study handouts exported as PDF.
- Roadmap phase 6: meeting-style lessons with an animated teacher, visual identity (logo,
  palette, fonts, icons) and UX (Today screen, onboarding, empty states).
- Roadmap phase 7: more natural speech, female and male voices (Kokoro), voice samples.

### Changed
- README: features, running, packaging and development checks.
- Architecture document: decisions on speech, AI, edital excerpt, background work and
  translations.
- Agent instructions: actual speech stack (Whisper on candle, Piper as a child process)
  and the rule that every UI string comes from the translation files.

## [0.7.0] - 2026-10-27

### Added
- App icon drawn in code and embedded into `know-giver.exe`
  (`cargo run -p kg-ui --example write_icon` regenerates the `.ico`).
- `scripts/package.ps1`: release build and portable zip
  (`dist/KnowGiver-<version>-windows-x64.zip`).
- Inno Setup script for a per-user Windows installer in Portuguese and English, built by
  the package script when Inno Setup 6 is installed.
- `LEIA-ME.txt` with first steps for end users.

## [0.6.0] - 2026-10-27

### Added
- Desktop interface (egui) with seven screens:
  - **Edital**: pick the PDF, see what was extracted, set weeks, hours per week and role,
    generate the plan; list, open and delete saved plans.
  - **Study plan**: by week (current week first) or by subject, with status, difficulty,
    reviews due and shortcuts to lesson and quiz.
  - **Lesson**: transcript, voice orb that shows listening, thinking and speaking, mic
    level, typed fallback, warnings when speech models are missing.
  - **Quiz**: one question at a time, right/wrong feedback with explanation, score.
  - **Review**: topics due today and in the next days; AI recall question, graded answer,
    or self-grading.
  - **Progress**: totals, per-subject bars, Markdown report export.
  - **Settings**: language, AI server, key and per-task models, connection test, voice
    options, local model downloads with progress.
- Translations in `locales/pt-BR.yml` and `locales/en.yml`; no hardcoded UI text. Tests
  check that both languages have the same keys and that every key used in code exists.
- Calm light and dark theme, notices as toasts, badges in the sidebar.
- `know-giver` binary: reads `.env` from the working folder or next to the executable,
  no console window in release builds.
- Snapshot test that renders every screen to PNG (needs a GPU, ignored by default).

### Fixed
- A global `OPENAI_API_KEY` in the system no longer overrides the project's `.env`.

## [0.5.0] - 2026-10-27

### Added
- Engine that owns all app state: the UI sends commands, slow work runs on worker
  threads, and results come back as events. Results from closed sessions are dropped.
- Edital import and plan generation; several plans, with the active one remembered.
- Voice lesson loop: listen → transcribe → tutor → speak sentence by sentence, with
  interrupt and an optional hands-free mode that listens again after the tutor speaks.
- Quizzes recorded and turned into a spaced-repetition grade.
- Reviews: AI recall question and AI-graded answer, or self-grade; SM-2 scheduling.
- Settings stored in SQLite; an API key that comes from `.env` is not copied there.
- Model downloads with progress, cancel and remove.
- `e2e` example: real edital → plan → quiz → review against the configured AI server.

### Fixed
- Quiz options are shuffled after generation; the model tended to put the right answer
  first.

## [0.4.0] - 2026-10-27

### Added
- Microphone capture (cpal) with noise-floor end-of-speech detection and idle timeout.
- Speech-to-text with Whisper on candle, pure Rust on CPU: slaney mel filterbank,
  byte-level token decoder, greedy decoding with a repetition guard, silence skip.
- Text-to-speech with the Piper executable as a child process, text split into sentence
  chunks so speech starts early.
- Playback on its own thread (rodio).
- Local model store: Whisper tiny/base/small, Piper, pt-BR voices Faber, Cadu and Jeff;
  downloads through `.part` files so interrupted downloads never look installed.
- `stt_check` and `voice_check` examples.

## [0.3.0] - 2026-10-27

### Added
- OpenAI-compatible chat client (Z.ai/GLM, Ollama, LiteLLM) with a model per task and a
  fallback model on rate limits and server errors.
- Configuration from `.env`: `OPENAI_API_BASE`, `OPENAI_API_KEY`, `MODEL_*`.
- Tutor prompts in `crates/ai/prompts/` (pt-BR): study plan, lesson, quiz, review
  question, review grading.
- JSON tasks with one retry on invalid JSON.
- `live_check` example that exercises every task against the real endpoint.

### Changed
- `reasoning_effort: "low"` on every request. Without it, GLM 5.x spent the whole token
  budget reasoning on a full edital and returned no plan.

## [0.2.0] - 2026-10-27

### Added
- Edital text extraction from PDF (pdf-extract), safe against extractor panics.
- Whitespace normalization and a syllabus-aware excerpt for the prompt: the opening of
  the edital plus its "conteúdo programático" (TJ-CE edital: 111k → 25k characters).

## [0.1.0] - 2026-10-27

### Added
- Cargo workspace (`crates/*`) with shared dependencies and lints: no `unwrap`, `expect`
  or `panic!` outside tests.
- `kg-study`: study plans (subjects, topics, difficulty, status, week), SM-2 spaced
  repetition, multiple-choice quizzes, and SQLite storage with migrations.
- `.gitignore` and `.env.example`.
