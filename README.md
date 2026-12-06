<p align="center">
  <img src="crates/ui/assets/icon.png" width="128" height="128" alt="Know Giver icon: Thoth as a baboon under the crescent moon, engraved, on a jade tile">
</p>

<h1 align="center">Know Giver</h1>

<h3 align="center">Your exam. Your plan. A teacher who talks back.</h3>

<p align="center">
  <a href="README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.zh-Hans.md">简体中文</a> · <a href="README.zh-Hant.md">繁體中文</a>
</p>

<p align="center">
  <b>A desktop app that builds study plans for exams, built in pure Rust.</b><br>
  Drop in the exam notice or syllabus PDF, get a week-by-week plan, and study out loud with a tutor that listens, explains and quizzes you.
</p>

<p align="center">
  <a href="https://www.rust-lang.org"><img alt="Pure Rust, 2024 edition" src="https://img.shields.io/badge/pure%20Rust-2024-3f8f7c?style=flat-square&logo=rust&logoColor=white"></a>
  <a href="https://github.com/emilk/egui"><img alt="UI: egui" src="https://img.shields.io/badge/UI-egui%200.36-2c6b5c?style=flat-square"></a>
  <a href="https://www.sqlite.org"><img alt="Storage: SQLite" src="https://img.shields.io/badge/storage-SQLite-2c6b5c?style=flat-square&logo=sqlite&logoColor=white"></a>
  <a href="https://typst.app"><img alt="Handouts: Typst" src="https://img.shields.io/badge/handouts-Typst-2c6b5c?style=flat-square&logo=typst&logoColor=white"></a>
  <a href="https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b"><img alt="Speech to text: Nemotron, Parakeet and Whisper" src="https://img.shields.io/badge/speech-Nemotron%20%C2%B7%20Parakeet%20%C2%B7%20Whisper-2c6b5c?style=flat-square&logo=huggingface&logoColor=white"></a>
  <a href="https://github.com/rhasspy/piper"><img alt="Voices: Piper and Kokoro" src="https://img.shields.io/badge/voices-Piper%20%C2%B7%20Kokoro-2c6b5c?style=flat-square"></a>
  <img alt="AI: OpenAI-compatible APIs and GitHub Copilot" src="https://img.shields.io/badge/AI-OpenAI--compatible-2c6b5c?style=flat-square&logo=ollama&logoColor=white">
  <img alt="Sign in: ChatGPT, Claude Code, GitHub Copilot" src="https://img.shields.io/badge/Sign%20in-ChatGPT%20%C2%B7%20Claude%20Code%20%C2%B7%20Copilot-2c6b5c?style=flat-square&logo=openid&logoColor=white">
  <a href="https://github.com/ggml-org/llama.cpp"><img alt="Handwriting OCR: PaddleOCR-VL on llama.cpp" src="https://img.shields.io/badge/OCR-PaddleOCR--VL%20%C2%B7%20llama.cpp-2c6b5c?style=flat-square"></a>
  <img alt="GPU acceleration: CUDA, Vulkan and Metal" src="https://img.shields.io/badge/GPU-CUDA%20%C2%B7%20Vulkan%20%C2%B7%20Metal-2c6b5c?style=flat-square&logo=vulkan&logoColor=white">
  <img alt="Windows" src="https://img.shields.io/badge/-Windows-2c6b5c?style=flat-square&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0wIDBoMTEuNHYxMS40SDB6TTEyLjYgMEgyNHYxMS40SDEyLjZ6TTAgMTIuNmgxMS40VjI0SDB6TTEyLjYgMTIuNkgyNFYyNEgxMi42eiIvPjwvc3ZnPg%3D%3D&logoColor=white&labelColor=111111">
  <img alt="macOS" src="https://img.shields.io/badge/-macOS-2c6b5c?style=flat-square&logo=apple&logoColor=white&labelColor=111111">
  <img alt="Linux" src="https://img.shields.io/badge/-Linux-2c6b5c?style=flat-square&logo=linux&logoColor=white&labelColor=111111">
  <a href="#license"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2c6b5c?style=flat-square&logo=opensourceinitiative&logoColor=white"></a>
  <a href="https://github.com/czarist/know-giver/tags"><img alt="Latest version" src="https://img.shields.io/github/v/tag/czarist/know-giver?sort=semver&label=version&color=2c6b5c&style=flat-square&logo=github&logoColor=white"></a>
  <img alt="Languages: Portuguese, English, Japanese, Korean, Simplified and Traditional Chinese" src="https://img.shields.io/badge/languages-pt--BR%20%C2%B7%20en%20%C2%B7%20ja%20%C2%B7%20ko%20%C2%B7%20zh--Hans%20%C2%B7%20zh--Hant-2c6b5c?style=flat-square">
  <img alt="Local-first voice" src="https://img.shields.io/badge/voice-local--first-2c6b5c?style=flat-square">
  <a href="https://github.com/czarist/know-giver/actions/workflows/packages.yml"><img alt="Native packages build" src="https://img.shields.io/github/actions/workflow/status/czarist/know-giver/packages.yml?label=packages&style=flat-square&logo=githubactions&logoColor=white"></a>
</p>

<br>

<p align="center">
  <img src="docs/images/lesson.png" alt="A voice lesson: the teacher's portrait with live captions, the whiteboard with key points, and the student's microphone tile" width="100%">
</p>

<p align="center">
  <a href="#from-syllabus-to-plan">Syllabus → plan</a> ·
  <a href="#voice-lessons">Voice lessons</a> ·
  <a href="#a-whiteboard-that-shows-not-just-tells">Whiteboard</a> ·
  <a href="#teachers--voices">Teachers</a> ·
  <a href="#read-and-highlight-your-handouts">Reader</a> ·
  <a href="#practice-review-handouts">Practice</a> ·
  <a href="#written-answers">Written answers</a> ·
  <a href="#first-run">First run</a> ·
  <a href="#private-by-default">Privacy</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#development">Development</a>
</p>

<br>

## From syllabus to plan

The exam notice is read on your machine; only its syllabus goes to the AI.

- **Pick your role.** Some exams cover several positions. Know Giver finds them and
  asks which one you are applying for, so the plan has the shared subjects plus only
  *your* position's specific ones.
- **Your schedule.** Number of weeks and hours per week shape a plan by week, subject
  and topic. In the plan, group topics by week, subject or difficulty. Keep several
  exams side by side.
- **Scanned PDFs.** Pages without text can be transcribed by a vision model you configure.

<p align="center">
  <img src="docs/images/edital-roles.png" alt="Choosing the position from an exam notice that covers several" width="80%">
</p>

## Voice lessons

You speak, the tutor answers out loud, like a call with a patient teacher.

### 🎙️ Listening
Local speech recognition: **Parakeet** for live captions while you talk, **Whisper**
as a second opinion on short or doubtful answers. The microphone stays open for the
whole lesson, soft voices are brought up before recognition, and your turn ends after
a pause you choose in Settings, so you can stop to think of a word.

**Nemotron 3.5** (NVIDIA) recognizes speech by default from 8 GB of memory; below that,
Parakeet stays the default. You can change it in Settings → Voice. Nemotron is told the language instead
of guessing it, and in the first tests it made about half of Parakeet's mistakes. It runs
with CUDA on NVIDIA cards, Vulkan on AMD and Intel cards, and on the CPU otherwise.

### 🗣️ Speaking
The tutor starts talking with the first sentence of its answer, says "Hum." while it
thinks, and listens when you press the microphone (or hold Space), or by itself when it finishes with a question. Pressing the microphone while it talks stops it. Captions follow its voice, sentence by sentence, and the transcript stays open beside the lesson, where you can also type. Pause (⏸) holds the tutor mid-sentence without losing the rest of the answer, and play (▶), lit only while paused, picks up where it stopped.

### 🧭 A lesson with a beginning and an end
Every lesson follows a plan built from the topic's handout (or written by the
teacher): each step brings the handout's key points, the teacher checks you got them
before moving on, and everything the quiz will ask is covered along the way. You
always see where you are ("Step 2 of 5"), and the lesson closes with a summary and an
offer to take the quiz. Pick **Quick**, **Normal** or **Full** lessons in Settings.
Taken lessons get a tick in your plan and keep their plan, board and closing words to
look back at. Leave a lesson halfway and **Continue lesson** picks it up later. English
words and sentences can be read in an English voice of their own.

### 🧠 Teaching
Any OpenAI-compatible model (Ollama, LiteLLM, GLM, …) behind tutor prompts written for
spoken conversation: short turns, one idea at a time, questions back to you. Prompts
follow the app's language: Portuguese by default, English when the app is in English.

## A whiteboard that shows, not just tells

Besides key points, the tutor writes **formulas**, **diagrams**, **comparison tables**,
**timelines**, **mind maps**, **"on the exam" tips**, **worked examples**, and puts up
**pictures** from Wikipedia (only the search term leaves your computer).

<p align="center">
  <img src="docs/images/whiteboard.png" alt="Whiteboard entries: formula, diagram, table, timeline, mind map and exam tip" width="80%">
</p>

## Teachers & voices

Choose who teaches: **Helen**, **Lucy**, **Richard** or **Oliver** (in Portuguese: Helena,
Lia, Rafael and Otávio).
Ink portraits that breathe, blink, nod while you talk and move their lips with the voice:
human enough to talk to, drawn enough to stay out of the uncanny valley.

Ten voices, half of them female, from **Piper** and **Kokoro**, all running locally,
plus four English voices for English passages (US and UK accents). On macOS only the
Kokoro voices are available: Piper has no official build that works there.

<p align="center">
  <img src="docs/images/teachers.png" alt="The four teachers in their states: resting, listening, thinking and speaking" width="70%">
</p>

## Read and highlight your handouts

Generated handouts open right inside the app, page by page, exactly as their PDF.
Drag over a passage to highlight it, click it to write a note, and find every
highlight in the side list. Jump through the contents, type a page, grab the page to
move it, or click the mouse wheel to scroll on its own. Know Giver remembers where you
stopped and how much of each handout you have read, and saves a PDF with your
highlights when you want one.

<p align="center">
  <img src="docs/images/reader.png" alt="A handout open in the reader, with a highlighted passage, its note in the side list and the reading progress bar" width="100%">
</p>

## Practice, review, handouts

- **Quizzes** in the style of the exam, with explanations; real past questions
  when you upload past exams. Multiple choice, or Cebraspe-style true/false items
  scored the Cebraspe way (each wrong answer cancels a right one).
- **Mistakes notebook**: every question you miss is kept until you get it right; it
  opens the next quiz on the topic and the teacher goes over it in the lesson.
- **Spaced review (SM-2)**: topics come back right before you would forget them, as
  three questions read aloud that you can answer by speaking. The topic's handout
  opens beside the questions to look things up.
- **Code shown as code**: in the lesson chat, quizzes and reviews, code is drawn in a
  colored monospace block; the teacher comments on it and never reads it aloud.
- **Past exams and material**: past exams (with their answer key, in the same file or
  another one) and handouts, filtered against your
  syllabus, with the reason for whatever is set aside.
- **Handouts** per topic, subject or plan, with pictures, exercise cards and an
  answer key, saved as PDF.
- **Progress** per subject and **daily study time** that only counts active study.

## Mock exams

A whole exam in the notice's format, against the clock. **Read from the notice** finds how
many questions each subject has, the time, multiple choice or true/false, whether a wrong
answer cancels a right one and whether there is an essay; the app checks those numbers
against the notice's text and you can adjust any of them. **Generate a mock exam** writes
new questions in the exam board's style for every section, spread over the plan's topics
(past exams you added guide the style), and an essay proposal when the notice has a written
test.

Take it **on screen**, with the clock in the corner, or **print it**: a PDF with the
question booklet in two columns, a numbered essay sheet and an answer card with corner
markers. Doing it on paper, you copy your marks into the app's answer card and hand in. The
clock keeps going if you leave or close the app, and only one sitting runs at a time. The
grade is plain arithmetic on the saved key, per subject and with the notice's points: right,
wrong, blank, time used and whether you went over time. Missed questions go to your mistakes
notebook, the essay goes to Written answers to be photographed and graded, and the answer key
with explanations opens below. Ten new challenges come with it.

<table>
  <tr>
    <td><img src="docs/images/mock.png" alt="Mock exams: the format read from the notice, a button to generate one and past results"></td>
    <td><img src="docs/images/mock-sitting.png" alt="A sitting: the clock in the corner, the questions on screen and the answer card"></td>
    <td><img src="docs/images/mock-result.png" alt="A result: points per subject, right, wrong and blank, and the time used"></td>
  </tr>
</table>

## Challenges and achievements

The **Achievements** screen has **164 challenges** in 36 families, each level worth an
original achievement badge (jade, crescent moon, engraved like the app's mark). In each plan: lessons,
quizzes, right answers and perfect scores, missed questions won back, topics studied and
the share of the notice, plan weeks on track, topics and subjects mastered, reviews, past
exams, handouts and highlights, written answers when the notice has them, and mock exams. Across every
plan: study hours and days, plans made and the collection itself. First Step, Comeback, Plan in
Motion and Week on Track keep their own names.

Each family is one line: the next level, how far along you are (2/3), "level 3 of 11" and a
button to the lesson, quiz or review. Today shows the next one, quietly. The showcase has
every achievement, filtered by won or locked, with the details on hover; the level is the
rim's colour and one to three dots. Achievements are won only by rules in the code, from your
saved study, never by the AI; each plan keeps its own progress. Study from before this
feature counts too; when the history does not tell the day, the card says so. A short
notice appears after a lesson or quiz ends, never in the middle, and only once. No points,
no ranking, no streak to lose.

<table>
  <tr>
    <td><img src="docs/images/challenges.png" alt="Achievements: one line per family with its level, progress and a button to the next lesson or quiz"></td>
    <td><img src="docs/images/showcase.png" alt="The achievement showcase: achievements won in colour with the date, locked ones in grey with their progress"></td>
  </tr>
</table>

**Sounds and celebrations.** Soft, low interface sounds, a different one for each kind of button, a chime for right answers and a small fanfare with confetti when you finish a quiz or a lesson or win a challenge. Turn them all off, or one group at a time (hover, buttons, sidebar…), in Settings → Sounds and animations; animations turn off there too. Sounds stay silent while the microphone is taking your words.

## Written answers

When the exam notice has an essay or a discursive test, a **Written answers** area
appears. It never appears for a notice without one. A plan made before can have its
notice read again (**Re-read notice**) without losing topics, progress or handouts.

- **Prompts from your plan**: an argumentative essay, a technical discursive question or
  a case study, on topics you pick or on what you studied and missed. The criteria and
  points are shown before you write: the notice's own (with the passage quoted), yours,
  or Know Giver's generic ones, clearly labelled. The answer outline stays hidden until
  you hand in.
- **Write by hand, send photos**: JPEG or PNG pages, rotated, reordered, replaced or
  removed before sending. Dark, blurry or cut-off photos are flagged and you are asked
  for a new one instead of getting a grade.
- **Check the reading**: photo and transcript side by side. Your spelling and errors are
  kept; uncertain words are marked and never count against you. Fixing the reading is
  kept apart from the model's original; rewriting your answer becomes a new version.
- **Formative grade**: an estimated score per criterion and in total (summed by the app),
  with quotes that are checked against your text, strengths, problems with suggestions,
  three priorities and topics to review. Then the answer outline.
- **Progress**: scores by criterion across attempts graded on the same rubric, photo
  reading problems apart from writing and content ones, and recurring difficulties with
  examples from your own attempts.

By default, PaddleOCR-VL 1.5 (0.9B) reads photos locally through the bundled
[🦙 llama.cpp](https://github.com/ggml-org/llama.cpp) `llama-server` v0.8.0 runtime; its
first model download is about 1.82 GB from Hugging Face. In Settings → AI, you can explicitly
choose the configured vision API instead, which sends the photos to that provider.
Copilot is text-only, so it always uses local OCR. **Test image reading** checks the
selected backend. One photo can hold one page or an open notebook with two pages side by
side. Minimum hardware and handwriting accuracy have not yet been benchmarked; review
every transcript before grading. The build follows the dedicated graphics card, as speech
recognition does: CUDA on NVIDIA cards (the official llama.cpp CUDA build, about 590 MB,
downloaded with the model, or later from the same screen), 🔺 [Vulkan](https://www.vulkan.org/)
on AMD and Intel Arc cards (included in the Windows and Linux builds), and the CPU without a
dedicated card. A GPU build that fails to start falls back to the next one and finally to the
CPU. macOS builds use CPU.
The Windows installer bundles the required C++ runtime and Vulkan loader; a compatible GPU
driver is still needed for Vulkan.
With a reasoning API model, keep **Fast responses** on so a dense page is not lost to long
reasoning.

<table>
  <tr>
    <td><img src="docs/images/writing-check.png" alt="Checking the transcript: the photographed page beside the editable text, with uncertain words listed"></td>
    <td><img src="docs/images/writing.png" alt="A graded essay: criteria from the notice, estimated score per criterion with quotes, problems and suggestions"></td>
  </tr>
</table>

<table>
  <tr>
    <td><img src="docs/images/today.png" alt="Today: streak, reviews due and next step"></td>
    <td><img src="docs/images/board.png" alt="Exam board: past questions matched to the plan, with the ones out of scope set aside"></td>
  </tr>
</table>

## First run

Five short steps before anything else: language, your name, a teacher, your AI service and
its API key or account sign-in, and the terms. Pick from 22 providers with their logos:
**Z.ai** is recommended for value and **Claude** for accuracy, each with a link to create
a key. Load the models your key can use, or type any model name. A short tour of the
screens follows. Plans made before are kept.

GitHub Copilot can be connected with your GitHub account through the official Copilot CLI,
without an API key. The CLI normally stores sign-in credentials in the operating system
keychain; if it is unavailable, the CLI may use a plain-text config file
(`~/.copilot/config.json`). Know Giver does not save the credentials in its database.
Copilot in this integration accepts text, not images.

**Sign in with an account you already have.** The AI step opens on *Sign in with an account*, for people who pay for a chat plan and have never made an API key: **ChatGPT** (OpenAI's official *Sign in with ChatGPT*: lessons count toward your ChatGPT plan), **Claude** (through Claude Code, Anthropic's official program, signed in with your Claude Pro or Max account; Know Giver can install it for you) and **GitHub Copilot**. Each one signs in on its owner's page; Know Giver never sees your password. Know Giver is not affiliated with OpenAI, Anthropic or GitHub.

<p align="center">
  <img src="docs/images/setup-ai-account.png" alt="The AI step's Sign in with an account tab: ChatGPT, Claude and GitHub Copilot, each with its sign-in button" width="60%">
</p>

**Free or paid.** Besides *Sign in with an account*, the AI step has two more tabs. *Paid* shows the recommended services (Z.ai for
value, Claude for accuracy). *Free* lists services with a free plan (Gemini, Mistral,
OpenRouter, Groq, NVIDIA, GitHub Models, and Ollama or LM Studio on your own computer), each
with the model the plan covers, what it does with what you send (some free plans train on
it) and a link to its limits and rules.

**Your region's way of studying.** Lessons, quizzes, handouts and written answers follow
how people prepare for exams where you live: in Brazil, Cebraspe true/false items and
five-option questions from FCC and FGV, and an essay counted in lines; in Japan, five-option
questions and a 小論文 counted in characters; in South Korea, the civil service exams'
four-option questions and the CSAT (수능); in mainland China, the 行测 and the 申论; in
Taiwan and Hong Kong, their civil service formats; in the US and UK, standardized tests, the
bar and mark schemes. The exam notice and past exams always come first.

<p align="center">
  <img src="docs/images/setup-ai-free.png" alt="The AI step's Free tab: services with a free plan, the model each covers and what it does with your data" width="60%">
</p>

<table>
  <tr>
    <td><img src="docs/images/setup-ai.png" alt="First run, AI step: the two recommended providers, then provider, API key or account sign-in and model"></td>
    <td><img src="docs/images/setup-terms.png" alt="First run, terms step: the main points, the full terms of use and the agreement box"></td>
  </tr>
</table>

<p align="center">
  <img src="docs/images/tour.png" alt="The guided tour: the Lesson entry marked in the sidebar with a card explaining the screen" width="80%">
</p>

**Moving to another computer.** Settings → *Move to another computer* saves your plans, progress, handouts, written answers and preferences in one `.kgbackup` file. On the new computer, open it from the first screen of the setup (*Import backup*) or from Settings: only the AI is left to set up, since the AI service, its key, models and connected accounts never go into the file. Importing replaces that computer's study, after keeping a copy of it in the `backups` folder of the app's data.

**During the lesson.** The headphones button switches the microphone and the sound (to a headset, say) without stopping the lesson; Settings → Microphone and sound keeps the choice. The board keeps everything written in the lesson, with arrows to page back, and shows code in a dark panel with line numbers and syntax colors. English terms are said by the tutor's own voice, with a Brazilian pronunciation, and shown as written. The chat takes colored emoji, and you can react to what the tutor says as in Teams (👍 ❤️ 😂 😮 😕 🙏): the tutor reads the reaction and your mood, and 😕 brings another explanation.

**My study preferences.** The tutor notes how you like to learn (practical examples, a slower pace, what you find hard) and reads those notes at the start of each lesson. They are a text file you can edit in Settings → My study preferences or in any editor; what you write comes first. They stay on your computer, go to the AI with the lesson and travel with backups. On by default; turn them off in the same place.

## Private by default

- Speech recognition and the voices run on your machine. Recordings never leave it.
- Your data (SQLite database, models, log) lives in `%LOCALAPPDATA%\KnowGiver`, or in
  `KG_DATA_DIR` when set.
- Handwritten photos are read locally by default and stay on this computer. If you
  explicitly choose the external vision API in Settings → AI, photos are sent to that
  provider; Copilot always uses local OCR. The app says where before sending; photos stay
  in your data folder and are deleted with their attempt. Logs never hold images, answers
  or keys. Scanned-PDF pages are sent to the configured vision model only when you request
  their OCR. Installing local OCR downloads about 1.82 GB from Hugging Face.
- When it opens, the app asks GitHub for the latest version; only that request is sent,
  and Settings → About and updates turns it off.
- No account, telemetry or ads. Read the [Terms of Use](docs/legal/terms-of-use.en.md) and
  the [Privacy Policy](docs/legal/privacy-policy.en.md) (EU, UK and US), also shown in the
  app.

## Install

Each version is published as a [GitHub release](https://github.com/czarist/know-giver/releases/latest) with packages for Windows (x64), macOS (Apple silicon) and Linux (x86_64). One command downloads the latest, checks it against the release's checksums and installs it for your user, without administrator rights. Your plans and progress are kept.

**System requirements:** 8 GB of memory minimum. Recommended: 16 GB and a dedicated graphics card with 4 GB. From 8 GB, speech is recognized by Nemotron (on a dedicated card of 2 GB or more with CUDA on NVIDIA and Vulkan on AMD and Intel, otherwise on the processor); below 8 GB, by Parakeet. About 2 GB of disk for the voice and speech models, downloaded when you first need them.

**Windows** (PowerShell):

```powershell
irm https://raw.githubusercontent.com/czarist/know-giver/main/scripts/install.ps1 | iex
```

**macOS** (Terminal):

```bash
curl -fsSL https://raw.githubusercontent.com/czarist/know-giver/main/scripts/install.sh | bash
```

**Linux** (terminal):

```bash
curl -fsSL https://raw.githubusercontent.com/czarist/know-giver/main/scripts/install.sh | bash
```

Windows installs to `%LOCALAPPDATA%\Programs\KnowGiver` with a Start menu entry; macOS to `~/Applications/Know Giver.app`; Linux to `~/.local/opt/KnowGiver`, with the `know-giver` command and an applications menu entry.

If Claude Code is not installed, the first install also offers to install it with Anthropic's official installer, so you can use a Claude subscription. Know Giver can also install it later from the AI step.

A first install asks whether to add a **desktop shortcut**; updates keep your choice. **To uninstall**: on Windows, Settings → Apps → Know Giver (or *Uninstall Know Giver* in the Start menu, also `unins000.exe` in the program folder); on macOS, `"~/Applications/Know Giver.app/Contents/Resources/uninstall.sh"`; on Linux, `~/.local/opt/KnowGiver/uninstall.sh`. The uninstaller asks whether to delete your study data too, and keeps it unless you say yes.

**Updates:** when a newer version is out, a slim bar at the top of the app offers it with a green download button. The app downloads it, checks it, installs it and opens again. If GitHub's limit for checks is reached (an internet address shared by many homes), the app reads the release page instead. Settings → About and updates turns the check off.

## Quick start

```bash
cargo run --release
```

The first run asks for five things before anything else opens: language, your name, a
teacher, the AI service and your key, and agreement to the terms. Pick the provider and
the model from the list (**Z.ai** is recommended for value, **Claude** for accuracy, each
with a link to create a key), or load the models your key can use. A short tour of the
screens follows. Plans made before are kept.

Closing the window keeps the app in the system tray: double-click the icon to reopen it, or click it once for the menu (open or quit). Opening Know Giver again while it runs brings back the same window; there is only ever one copy and one tray icon. During installation, you can choose whether it starts with the system and whether to receive study reminders (every 3 hours by default, from 30 minutes to 8 hours in Settings); both are off by default. The reminder is a small Know Giver window in the corner of the screen, with the subjects furthest behind and a button to start studying. Reminders come while you are away from the app (in the tray, minimized or behind other windows), not during a lesson, quiz or review, and only while the active plan has unfinished subjects.

For development, `.env` (copy `.env.example`) can still set the endpoint and models;
`.env` overrides global variables with the same name. `OPENAI_API_KEY` is only used with
the endpoint it comes with (`OPENAI_API_BASE`); for another provider, type its key in
Settings and save. Download the speech models in
Settings. Rust 1.95 or newer.

**Windows package:**

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
```

Creates `dist\KnowGiver-<version>-windows-x64.zip`, plus an installer when
[Inno Setup 6](https://jrsoftware.org/isinfo.php) is installed.

## Development

```
crates/
  app/      # know-giver binary (entry point, icon)
  ui/       # egui interface (screens, theme, translations)
  engine/   # app state, commands, background work, voice loop
  study/    # plans, reviews (SM-2), quizzes, SQLite storage
  ai/       # OpenAI-compatible client, Copilot SDK adapter + prompts
  audio/    # mic capture, Parakeet/Nemotron/Whisper STT, Piper/Kokoro TTS, playback, downloads
  pdf/      # edital text extraction, roles
  handout/  # study handouts rendered to PDF with Typst
locales/    # UI translations (pt-BR, en)
tools/      # artwork generators (icon, teacher portraits)
```

Dependencies point one way: `app → ui → engine → {study, ai, audio, pdf, handout}`.
See [docs/architecture.md](docs/architecture.md).

```bash
cargo fmt
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Building the whole workspace keeps every CPU core busy for minutes. On a machine that
overheats or has a weak power supply, limit the jobs: `cargo test -j 2 --workspace --
--test-threads=2` (or `jobs = 2` under `[build]` in `.cargo/config.toml`).

Manual checks against real services (need `.env` and network):

```bash
cargo run -p kg-ai --example live_check                          # every AI task (KG_PROMPT_LANG=en for English prompts)
cargo run -p kg-engine --example e2e -- edital.pdf                # import → plan → quiz → review → handout
cargo run --release -p kg-audio --example parakeet_check -- <models-dir> fala.wav
cargo run --release -p kg-audio --example nemotron_check -- <models-dir> rec/   # Nemotron (pt-BR) vs Parakeet, WAVs or folders
KG_SNAPSHOT_DIR=shots cargo test -p kg-ui snapshots -- --ignored  # renders every screen to PNG
```

More: [native/CUDA builds](docs/builds.md), [Kokoro evaluation](docs/kokoro-evaluation.md),
[validation notes](docs/validation-v0.15.md),
[written answers manual check](docs/validation-discursive.md).

## Credits

- App icon and cover art: Thoth as a baboon under the crescent moon, on a jade tile, by
  [Cezar Trentin](https://cezartrentin.dev) (`crates/ui/assets/art/thoth-tile.png`);
  `python tools/icon.py` builds the app and Windows icons from it.
- Fonts: [Inter](https://rsms.me/inter/) and [IBM Plex Mono](https://github.com/IBM/plex),
  SIL Open Font License (`crates/ui/assets/fonts`).
- Teacher portraits (`crates/ui/assets/teachers`): "Lorelei" by Lisa Wischofsky,
  CC0 1.0, through [DiceBear](https://www.dicebear.com/styles/lorelei/); rebuilt with
  `python tools/teachers.py`.
- Dii voice (downloaded on demand): [OpenVoiceOS/pipertts_pt-BR_dii](https://huggingface.co/OpenVoiceOS/pipertts_pt-BR_dii),
  CC BY-NC-ND 4.0, personal non-commercial use.
- Nemotron speech recognition (downloaded on demand): [nvidia/nemotron-3.5-asr-streaming-0.6b](https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b),
  OpenMDW-1.1, run by NVIDIA's [NeMo-Speech.cpp](https://github.com/NVIDIA/NeMo-Speech.cpp), Apache-2.0.
- Whiteboard pictures are shown from [Wikipedia](https://pt.wikipedia.org); the
  caption names the article, where each picture's author and license are listed.
- Icons: [Lucide](https://lucide.dev), ISC license (`crates/ui/assets/icons`).
- Colored emoji: [Twemoji](https://github.com/jdecked/twemoji), graphics under CC-BY 4.0 (`crates/ui/assets/emoji`).
- Achievement badges (`crates/ui/assets/stickers`): original SVGs made for Know Giver,
  under the project's license.
- AI provider logos: [Simple Icons](https://simpleicons.org), CC0 (`crates/ui/assets/providers`);
  the logos are trademarks of their owners, shown only to identify each service.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache License 2.0](LICENSE-APACHE), at your
option (`MIT OR Apache-2.0`). Unless you state otherwise, any contribution you submit for
inclusion is dual-licensed the same way, without additional terms.

Third-party fonts, portraits and voices keep their own licenses, listed under
[Credits](#credits). To report a vulnerability, see [SECURITY.md](SECURITY.md).
