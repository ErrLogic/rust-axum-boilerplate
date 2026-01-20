# Rust Axum API Boilerplate

Production-ready Rust REST API boilerplate built with **Axum**, **SQLx**, and **PostgreSQL**, designed with clean architecture and scalability in mind.

---

## ✨ Features

- ⚡ **Axum** async web framework
- 🗄️ **PostgreSQL** with **SQLx**
- 🧱 Clean Architecture (handler → service → repository)
- 🔐 Authentication-ready (bcrypt password verification)
- 📦 DTO-based request & response layer
- 🧰 Centralized error handling
- 📝 Structured logging with **log4rs**
- 🌱 Environment-based configuration (`.env`)
- 🛑 Graceful shutdown support

---

## 🗂️ Project Structure

```text
src/
├── config/        # Environment & database configuration
├── dto/           # Request & response DTOs
├── entity/        # Database models
├── repository/    # Data access layer (SQLx)
├── service/       # Business logic
├── handler/       # HTTP handlers (Axum)
├── routes/        # Route definitions
├── middleware/    # Custom middleware
├── error/         # Domain & API errors
├── response/      # Standard API responses
├── state/         # Shared application state
└── main.rs        # Application entry point
```

---

## ⚙️ Requirements

* Rust **1.75+**
* PostgreSQL **13+**
* Cargo
* Linux / macOS (Windows via WSL recommended)

---

## 🚀 Getting Started

### 1️⃣ Clone the repository

```bash
git clone https://github.com/ErrLogic/rust-axum-boilerplate
cd rust-axum-boilerplate
```

### 2️⃣ Setup environment variables

Create a `.env` file:

```env
APP_NAME=rust-api
APP_URL=127.0.0.1
APP_PORT=8000

JWT_SECRET=secret
JWT_TTL_IN_MINUTES=30

DATABASE_URL=postgres://user:password@localhost:5432/rust-api
```

### 3️⃣ Run the application

```bash
cargo run
```

Server will start at:

```
http://127.0.0.1:8000
```

---

## 🧪 Example API Flow

* `POST /auth/login`
* Validate request DTO
* Fetch user via repository
* Verify password via service
* Generate token
* Return structured JSON response

---

## 📝 Logging

This project uses **log4rs** with daily file rotation.

* Console logging
* File logging
* Configurable via `log4rs.yaml`
* Graceful shutdown logging

---

## 🧠 Design Philosophy

This boilerplate is designed to:

* Be **easy to extend**
* Stay **testable & maintainable**
* Separate **business logic from infrastructure**
* Scale from **small services to production workloads**

---

## 📌 Notes

* This project avoids framework magic
* Explicit error handling over panics
* Repository layer is **database-focused only**
* Service layer owns **business rules**

---

## 📄 License

MIT License

---

## 🤝 Contributions

Pull requests and discussions are welcome.
This project is intended as a **learning reference and production starter**.