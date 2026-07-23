# Roadmap

## Phase 5.12 — Release Candidate [Current]
- [x] Placeholder completion (queue worker, dispatcher, timestamps)
- [x] Dead code cleanup
- [x] Timestamp consistency
- [x] Documentation (README, CHANGELOG, ARCHITECTURE, ROADMAP, KNOWN_ISSUES, CONTRIBUTING)
- [x] Build verification (cargo check, clippy, tests)
- [x] Package metadata update

## Phase 6 — Final Audit & Release

### Security Audit
- [ ] Path traversal hardening for all file operations
- [ ] API key storage best practices (keyring/os-keychain)
- [ ] Input validation audit
- [ ] Sensitive data exposure review in logs
- [ ] CSP policy configuration

### Performance Optimization
- [ ] Virtual scrolling for large libraries (10k+ comics)
- [ ] Lazy loading for reader pages
- [ ] Database query optimization with prepared statements
- [ ] Thumbnail generation parallelization
- [ ] Memory-mapped file reading for large CBZ archives
- [ ] WebAssembly OCR backend option

### Feature Completeness
- [ ] CBR (RAR) archive support
- [ ] PDF import support
- [ ] Multi-language OCR (Tesseract integration)
- [ ] Real-time translation streaming
- [ ] Plugin system for custom backends
- [ ] Dark/light theme support
- [ ] Keyboard shortcuts customization
- [ ] Export translated comics as CBZ

### Testing
- [ ] Integration tests for critical paths
- [ ] UI component tests
- [ ] Performance benchmarks
- [ ] Cross-platform testing (Windows, macOS, Linux)

## Future Phases

### Phase 7 — Cloud & Sync
- Cloud backup of library metadata
- Reading progress sync across devices
- Shared translation memories

### Phase 8 — Community & Extensions
- Community translation models
- User-contributed bubble detection models
- Custom theme/style marketplace
