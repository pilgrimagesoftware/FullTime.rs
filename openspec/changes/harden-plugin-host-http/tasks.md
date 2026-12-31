## 1. Host fetch

- [x] 1.1 Require `https` on the request and each redirect hop
- [x] 1.2 Follow exactly `MAX_REDIRECTS` redirects
- [x] 1.3 Connect and request timeouts
- [x] 1.4 Stream and cap response bodies
- [x] 1.5 One client per loaded plugin

## 2. Verification

- [x] 2.1 Drop the 5 s sleep from the undeclared-redirect test
- [x] 2.2 Tests: non-https, downgrade, redirect limit, oversized body, timeout
- [x] 2.3 Run `plugin-host` tests in `pr.yaml`
