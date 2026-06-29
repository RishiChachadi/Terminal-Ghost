# 👻 Terminal Ghost

> **Replay your intent. Not just your history.**

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/Status-Hackathon_MVP-blue.svg)]()

Terminal Ghost is a local-first developer tool that replaces standard shell history with a **Developer Memory Graph**. It intercepts commands with zero latency, uses a local LLM to reason about your intent, and maps isolated executions to Git commits, environment variables, and outcomes. 

Built by **Team Phantom** for #Hackathon2026.

---

## 🛑 The Problem
Developers lose **70% of their mental context within 48 hours** of a complex CLI workflow. Standard shell history (`history | grep`) only records raw text strings. It doesn't remember *why* you installed a package, which specific bug it was meant to fix, or whether it actually worked.

## 🟢 The Solution
Terminal Ghost captures the **story** behind the command line. Instead of just logging `npm install next-auth`, Ghost records the Git branch, the active Docker containers, the timestamp, and uses local AI reasoning to store the actual intent. 

### Core Features

* 🧠 **Semantic Search (GraphRAG):** Stop using `grep`. Ask your terminal natural language questions like: *"Why did I install Nginx?"* or *"How did I fix that Docker port error last month?"*
* ⏪ **Intent Replay (Digital Time Machine):** Ask Ghost to recreate your environment from two weeks ago. It dynamically generates a state diff and Dockerfile to restore your exact workspace.
* ⚡ **Zero-Latency Capture:** Terminal hooks communicate with the background daemon via asynchronous **Unix Domain Sockets (UDS)**. Your shell never freezes waiting for the AI to process.
* 🛡️ **Proactive Mistake Detection:** Ghost calculates vector similarity on the fly. If you are about to execute a command that historically caused a fatal error, the terminal warns you *before* execution.
* 🔒 **100% Local Privacy:** Your data never leaves your machine. All embeddings and LLM reasoning happen locally via Ollama.

---

## 🏗️ Architecture Stack

Terminal Ghost is designed with a layered, performance-first architecture:

1. **Capture (Zsh/Bash):** A lightweight `preexec` hook intercepts commands.
2. **Daemon (Rust):** `ghostd`, a high-performance background daemon, receives payloads via UDS and manages state.
3. **Memory (SQLite + LanceDB):** A hybrid database approach. SQLite handles deterministic relational data (timestamps, CWD, exit codes), while LanceDB handles vector embeddings for semantic search.
4. **Intelligence (Ollama):** A local, small-parameter LLM (like Llama 3 or Mistral) parses command context into the Memory Graph.

---

## 🚀 Quick Start

### Prerequisites
* Rust (`cargo`)
* Zsh or Bash
* [Ollama](https://ollama.com/) running locally (with your preferred model pulled)

### Installation

1. **Clone the repository: (Still under building)**
   ```bash
   git clone [https://github.com/team-phantom/ghost.git](https://github.com/team-phantom/ghost.git)
   cd ghost
   
