# Tasks: add-genesis-doctorcheck

## 1. Spec-first

- [x] 1.1 Write proposal + delta spec (specs/doctor-checks/spec.md)

## 2. RED

- [x] 2.1 tests/doctor_checks.rs: pass path per check (tempdir with good state)
- [x] 2.2 tests/doctor_checks.rs: fail path per check (tempdir with bad state:
      missing artifact, corrupt JSONL, empty runners, no `just ci`, dangling
      fixture path) — never by breaking the repo itself

## 3. GREEN

- [x] 3.1 src/doctor.rs: four DoctorCheck impls following the genesis
      registration pattern (empty Vec = pass, Warning = warn, Error = fail)
- [x] 3.2 `checks()` + `run(root)` public API on `heaven::doctor`
- [x] 3.3 Orchestrator wiring (Main scope): `src/lib.rs` add `pub mod doctor;`
      and replace the `Command::Doctor` stub in `src/cli.rs` with
      `heaven::doctor::run` + `Output::emit` of the `DoctorReport`

## 4. Verify (Main scope)

- [ ] 4.1 `cargo test --test doctor_checks` green
- [ ] 4.2 `openspec validate add-genesis-doctorcheck --strict`
