<img src="src-tauri/icons/128x128@2x.png" width="128" alt="The ynava icon: a white comet on a pink-to-purple squircle">

# ynava

*You need a virtual assistant.*

A desktop home for everything in flight across my personal and work projects: pull requests waiting on my review, my own open pull requests, what's next from Jira and Trello, and the Solo agents working on it all.

ynava reads everything live from the tools that already own the data (GitHub, Jira, Trello and Solo) instead of keeping its own copy. When one source fails, the rest of the page still loads and says what went wrong.

Built with [Laravel for Rust](https://laravel.com/rust), Inertia, React, [Flux for React](https://fluxui.dev) and [Tauri](https://tauri.app).

![The Home page: pull requests needing attention, and tasks in progress with their agents and PRs](docs/screenshots/home.png)

## Pages

- **Home**: what needs me now and what's in progress.
- **Pull requests**: the review queue (PRs where I'm requested, or that changed since my last review, opened straight to the new changes) and my own PRs with their checks, reviews and merge state. Open one to read its changes in ynava and leave draft comments, suggestions and questions on its lines, then send them all to the Solo agent working on it, or start one. The agent's answers, and the commits it pushed for them, show up on each item, which you can reply to with follow-ups or resolve as you go. Syntax highlighting, and collapsing the files you've marked viewed, work like GitHub's.
- **Tasks**: my Jira tickets and cards from my Trello boards, with the PRs and running agents that name each one. Start a Solo agent on a task from its row.
- **Projects**: Solo projects grouped by workspace, with a button to start an agent in each.

| Pull requests | Tasks | Projects |
| --- | --- | --- |
| ![Pull requests page](docs/screenshots/pull-requests.png) | ![Tasks page](docs/screenshots/tasks.png) | ![Projects page](docs/screenshots/projects.png) |

## Requirements

- Rust and Node.js
- These CLIs, installed and signed in:
  - [`gh`](https://cli.github.com) for GitHub
  - [`jira`](https://github.com/ankitpokhrel/jira-cli) for Jira
  - [`solo`](https://soloterm.com) for projects and agents
- A Trello API key and token, from [trello.com/power-ups/admin](https://trello.com/power-ups/admin)

## Setup

```sh
npm install
cp .env.example .env
```

ynava keeps its data in SQLite, at `storage/app/database.sqlite`. In `.env`, fill in:

```sh
# Comma-separated board IDs or short links (trello.com/b/{board}/...)
TRELLO_KEY=
TRELLO_TOKEN=
TRELLO_BOARDS=

# Which Solo project a task's agents start in: a Jira project key or Trello board name, a colon, then the Solo project.
SOLO_PROJECTS=
```

Run the migrations:

```sh
cargo run -- migrate
```

## Running

```sh
npm run desktop
```

This starts the server, queue worker and Vite, and opens ynava in a desktop window. Its Dock icon carries a yellow DEV banner, so you can tell it from the installed app. Use `npm run dev` to run it in the browser at http://localhost:8000 instead.

### Installing the app

```sh
npm run desktop:build
```

This builds `src-tauri/target/release/bundle/macos/ynava.app`, with its own release build of the server and frontend inside. Move it to `/Applications`. It starts its server on port 8765, so it runs alongside `npm run dev`, and stops it when you quit.

The app reads its settings from `~/Library/Application Support/com.techenby.ynava/.env`, so copy your `.env` there:

```sh
mkdir -p ~/Library/Application\ Support/com.techenby.ynava
cp .env ~/Library/Application\ Support/com.techenby.ynava/.env
```

It keeps its data in `database.sqlite` in the same folder, and runs the migrations each time it opens. The server's log is in `~/Library/Logs/com.techenby.ynava/server.log`. Build and install again to pick up new changes.

## Development

```sh
cargo test                  # Rust tests
cargo clippy --all-targets  # Rust lints
cargo fmt                   # Rust formatting
npm run types:check         # TypeScript
npm run check               # Frontend lint and format
```

## License

MIT. See [LICENSE.md](LICENSE.md).
