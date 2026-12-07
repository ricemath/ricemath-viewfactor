# Worker notes: VIEWF-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB
Plan: make wasm/js an installable npm package @ricemath/viewfactor.
- package.json: drop private, version 0.1.0, files, publishConfig, repository, engines.
- viewfactor.js: load() with no argument reads viewfactor.wasm next to the .js (file: URL -> node fs, else fetch).
- wasm/build-npm.sh builds and copies wasm + licence files; .gitignore lists the copies.
- wasm/js/README.md, .github/workflows/npm.yml (OIDC only), wasm/tests/package.mjs (node --test, npm pack + offline install).
Scope note: the task text also needs viewfactor.d.ts and .gitignore, which are outside the allowed list; edited minimally.
