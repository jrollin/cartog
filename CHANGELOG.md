# Changelog

## [0.40.0] - 2026-12-23

### Bug Fixes

- **mcp**: Show next steps and warnings to clients that read structured content only ([`abb1a95`](https://github.com/jrollin/cartog/commit/abb1a9537fec43e8a4cbaf6f254586fdfd98697e))
- **mcp**: Follow a cross-project match in the index it came from ([`2a08524`](https://github.com/jrollin/cartog/commit/2a085245909448c213d805604c6f84d879005b24))

## [0.39.0] - 2026-12-22

### Bug Fixes

- **index**: Update line numbers of unchanged symbols that moved ([`c4b8db8`](https://github.com/jrollin/cartog/commit/c4b8db81b4667265104257a0da509b03f5f521cc))
- **config**: Refuse a database path that belongs to another project ([`40a5d16`](https://github.com/jrollin/cartog/commit/40a5d160a4cd4177b35bc6ae1e63c06bdf5bcc73))
- **config**: Close gaps in the database ownership check ([`276e888`](https://github.com/jrollin/cartog/commit/276e8882a8412b7635cdebff731ebe861398456d))

### Features

- Query and search other indexed projects from one session ([`5772e1f`](https://github.com/jrollin/cartog/commit/5772e1f5eb74239f8da6710a192720f9e85aa0e5))

### Testing

- **self**: Stop macOS from killing the rollback test binary ([`02abfa5`](https://github.com/jrollin/cartog/commit/02abfa5166499a63e16e81d03e693ffaf227e970))

## [0.38.0] - 2026-12-14

### Bug Fixes

- **db**: Wait for the write lock instead of failing at once ([`e93862b`](https://github.com/jrollin/cartog/commit/e93862b18d6221c3c86b6b0f21fc0720b18ca138))
- Address review comments on lock cancel, hook error clear and key length ([`bce12ed`](https://github.com/jrollin/cartog/commit/bce12edfeba0d155cf0ff347280fec6e0e485558))

## [0.37.0] - 2026-12-10

### Bug Fixes

- **deps**: Clear serde_json, dompurify and glob advisories ([`0a87035`](https://github.com/jrollin/cartog/commit/0a87035ccf3641ac8458fba841c8abf55b93dbc0))
- Harden multi-repo workspaces against stray .git, wal growth and stuck exit ([`32be030`](https://github.com/jrollin/cartog/commit/32be0303ae1de029a2926a358e52ffbd0773f109))
- Address review comments on shutdown test, error banner and docs ([`85c1a71`](https://github.com/jrollin/cartog/commit/85c1a712c4b0c00174054a8e933cba943254ac7b))

## [0.36.2] - 2026-12-02

### Bug Fixes

- **deps**: Bump self_update to clear RUSTSEC-2026-0620 ([`bc6431f`](https://github.com/jrollin/cartog/commit/bc6431feeb907bcb1004e3a37e404f4a9699eda4))

### Build

- **deps**: Bump taiki-e/install-action ([`108ea98`](https://github.com/jrollin/cartog/commit/108ea98a9acab0b7a590d0b2b91f175e17372969))

## [0.36.1] - 2026-11-26

### Bug Fixes

- **deps**: Bump url and cookie for RUSTSEC advisories ([`c7fb722`](https://github.com/jrollin/cartog/commit/c7fb722ed8f1ce2936ad10ddd301b310fef609c2))

## [0.36.0] - 2026-11-17

### Bug Fixes

- **self**: Address review on update locking and schema guard ([`efc2a38`](https://github.com/jrollin/cartog/commit/efc2a38ccd36a17c90f83e3c50469b8b9be11fee))

### Build

- **deps**: Bump astro from 7.3.8 to 7.4.12 in /site ([`2fcacd3`](https://github.com/jrollin/cartog/commit/2fcacd3b93a283a6d3e83e71bf1df35be93ec19b))
- **deps**: Bump taiki-e/install-action ([`4014aac`](https://github.com/jrollin/cartog/commit/4014aacffe2c126ce5509b9e4681a90005a37d2b))

### Features

- **self**: Add self update --force and guard mixed-version peers ([`f8cc429`](https://github.com/jrollin/cartog/commit/f8cc429ef1161be869984ed30e18ab00fe4ce909))

### Testing

- **self**: Wait out ETXTBSY on freshly copied binaries ([`20d5c3f`](https://github.com/jrollin/cartog/commit/20d5c3fdbae378cee0f9fa52e79199f7c3c1dd39))

## [0.35.1] - 2026-11-13

### Bug Fixes

- **vscode**: Bump transitive deps for uuid, qs, follow-redirects advisories ([`5b8999f`](https://github.com/jrollin/cartog/commit/5b8999fa92d81cde50f26c4abe633aca4708941b))
- **deps**: Bump rmcp 3.10 and rusqlite 0.42 for RUSTSEC advisories ([`5040016`](https://github.com/jrollin/cartog/commit/5040016b231a7c0f7c626a22017accb88771566d))

### Build

- **deps**: Bump qs from 6.16.0 to 6.17.1 in /editors/vscode ([`566771c`](https://github.com/jrollin/cartog/commit/566771c11744ca2fb8bbb692b201871392b16e15))
- **deps-dev**: Bump follow-redirects in /editors/vscode ([`9daa3e8`](https://github.com/jrollin/cartog/commit/9daa3e8bca5bcaa8017ece34c59355f9255ee23a))
- **deps**: Bump the github-actions group with 6 updates ([`ecb09ad`](https://github.com/jrollin/cartog/commit/ecb09ade5bd2037ceb59b89612c692de576da4cc))
- **deps**: Bump the github-actions group with 2 updates ([`11359c2`](https://github.com/jrollin/cartog/commit/11359c279e17537bc994132d5c91fd0f8107b444))

### Documentation

- Document the VS Code publish workflow and secrets in AGENTS.md ([`14af24f`](https://github.com/jrollin/cartog/commit/14af24f7c212f0353495d834298dd16e67bb595f))
- Clarify that a green publish job proves one registry, not both ([`1c458de`](https://github.com/jrollin/cartog/commit/1c458de790ddfbe588ebd5b6585d6c4c9b5e5aa5))

### Testing

- **mcp**: Assert output schemas keep an object root under rmcp 3 ([`240c239`](https://github.com/jrollin/cartog/commit/240c239b3f35b83f6300bd30617abb47d322191f))

## [0.35.0] - 2026-10-26

### Bug Fixes

- **deps**: Bump rustls-webpki and webpki-roots for emSign advisories ([`41f4334`](https://github.com/jrollin/cartog/commit/41f4334c12f702153b50e1547f5213893184ffe7))
- **ide**: Count preflight failures in the ide --remove report ([`051b5b5`](https://github.com/jrollin/cartog/commit/051b5b58d8a4a0bbf771b9a3573531b646ec7f53))
- **ide**: Create the config temp file with its final mode and clean it up ([`3fffd7b`](https://github.com/jrollin/cartog/commit/3fffd7b92ed7f7785f1110f4cfd4194901f5b33d))
- **deps**: Clear undici and msal-node advisories in vscode extension ([`6ca158c`](https://github.com/jrollin/cartog/commit/6ca158cbf8b4d727075d2832f410c4deca4dde3c))

### Build

- **deps**: Bump dompurify from 3.4.16 to 3.4.17 in /site ([`ca8c634`](https://github.com/jrollin/cartog/commit/ca8c634456a7090dc30fdeb8b3822a8bad4ca194))
- **deps**: Bump undici from 8.11.2 to 8.12.3 in /site ([`90847b0`](https://github.com/jrollin/cartog/commit/90847b08006a278c88cfc6de9461300c21637379))
- **deps**: Bump zod from 4.6.5 to 4.6.7 in /site ([`78c4579`](https://github.com/jrollin/cartog/commit/78c457906d18faaefcf01efb160040a954673561))
- **deps**: Bump fast-uri from 3.1.8 to 3.1.9 in /editors/vscode ([`c2e881d`](https://github.com/jrollin/cartog/commit/c2e881dc9fde0b0a1635d848c9579193e84476b3))
- **deps**: Bump markdown-it from 14.3.2 to 14.3.3 in /editors/vscode ([`56dcb49`](https://github.com/jrollin/cartog/commit/56dcb4981d61c85f12f480051e230379bac72845))

### Documentation

- Fix agent snippet, skill size, client list and subagent guidance ([`4e9383f`](https://github.com/jrollin/cartog/commit/4e9383f1adeff4e5d06f964a10fa904de0aa86c2))
- Sync cli reference and tool counts, drop em-dashes ([`7e5539f`](https://github.com/jrollin/cartog/commit/7e5539fad46714697b1473f4a05a0b2d15d0bc58))
- Fix links, index entry and placeholder cells from review ([`67e429c`](https://github.com/jrollin/cartog/commit/67e429cf53008ef935a98cf392fbd5d2f1a16b64))

### Features

- **ide**: Wire Copilot CLI, Qwen, Cline, Kilo and Roo; Cursor user scope ([`e1c2eb5`](https://github.com/jrollin/cartog/commit/e1c2eb5a15e34124a6e5ed92bd9b23e82098430b))
- **ide**: Add cartog uninstall and ide --remove ([`ff17be5`](https://github.com/jrollin/cartog/commit/ff17be51b1c86181b8e04a3d0b1f682482d0fab9))
- **ide**: Add --rules to write cartog agent rule files ([`4142c7a`](https://github.com/jrollin/cartog/commit/4142c7a1f896f9d1576bc9cffe4235af48d29350))

### Testing

- **remote**: Isolate fixture git from user-global config ([`cc0f434`](https://github.com/jrollin/cartog/commit/cc0f434b6c360fbc777692e1fd1124402c7df001))

## [0.34.2] - 2026-10-19

### Bug Fixes

- **site**: Bump mermaid to 12 for katex GHSA-238p-pmpm-9mq7 ([`32f370e`](https://github.com/jrollin/cartog/commit/32f370e5c6d4b12897d83a4db4dfe4e5e2953f12))
- **deps**: Patch rustls and zip advisories, drop quick-xml ignores ([`560ecc8`](https://github.com/jrollin/cartog/commit/560ecc8ebefdc4c674d8a7bbc40eebf902e61382))
- **ruby**: Patch tree-sitter-ruby to the unreleased heredoc scanner fix ([`0a13446`](https://github.com/jrollin/cartog/commit/0a13446f3d941be8423efab25bff2f09d58d64da))

## [0.34.1] - 2026-10-09

### Bug Fixes

- **deps**: Bump rustls to 0.23.45 (RUSTSEC-2026-0285) ([`6fda751`](https://github.com/jrollin/cartog/commit/6fda751f42c7f0118af85a4a0755f5c3cd4b80f7))
- **deps**: Bump rmcp to 2.2 for GHSA-33f5-2c5q-wgwj, GHSA-9pj6-vhgr-3mwh, GHSA-9g45-5xwm-f3wc ([`ea43fe3`](https://github.com/jrollin/cartog/commit/ea43fe36ba8d596ac0cfa171f07438c146c4320f))
- **deps**: Npm audit fix in site ([`37a4697`](https://github.com/jrollin/cartog/commit/37a4697d6ccf187849e39f8f3579d426a999b550))
- **deps**: Npm audit fix in editors/vscode ([`486d847`](https://github.com/jrollin/cartog/commit/486d8476b86a4b415d923f3534e2687fe4ad6bd0))
- **swift**: Resolve calls under a prefix operator ([`9a8aff9`](https://github.com/jrollin/cartog/commit/9a8aff9aedd95828090fb32722db33e3cf4db1d2))

### Build

- Raise MSRV to 1.90 ([`a7174e5`](https://github.com/jrollin/cartog/commit/a7174e551a05a64d6b87a1d00a46407f441d8be0))

### Documentation

- **mcp**: Qualify the cancelled-request no-response wording ([`341a26c`](https://github.com/jrollin/cartog/commit/341a26c8e4d80c0352f5263ad9bc019f335c682b))

### Miscellaneous

- **deps**: Update dependencies within semver ranges ([`57f6659`](https://github.com/jrollin/cartog/commit/57f66592e7a135c495f03067f0a097ca49874992))

## [0.34.0] - 2026-09-10

### Bug Fixes

- **registry**: Review findings — leaking test, forget side effect, subdir naming ([`71fc1ec`](https://github.com/jrollin/cartog/commit/71fc1ecd1ceb4e5b81c6b6092f3671c05ee69274))
- **projects**: Say "no registry" rather than "could not be opened" ([`3c05313`](https://github.com/jrollin/cartog/commit/3c0531348a1b93f22ac9c75ef90449081d6774d5))
- **test**: Remove three load-induced flakes, one of them a real bug ([`dd7626e`](https://github.com/jrollin/cartog/commit/dd7626e1715c0bce4801371b2a7ee97b8c3815aa))
- **registry**: Second review round — four real bugs plus consistency ([`51d4624`](https://github.com/jrollin/cartog/commit/51d4624495830b76c444ead62c25ab5704830d64))
- **search**: Keep unreadable/elided diagnostics when no project matched ([`9b38205`](https://github.com/jrollin/cartog/commit/9b38205ebb2a3be77c3e49892d5ac8a71226992e))
- **test**: Deflake the foreign-peer apply bound by discarding a cold spawn ([`33828c3`](https://github.com/jrollin/cartog/commit/33828c31fa2ca101f56eae7b47c5cfc1169a3f44))
- **registry**: Keep markup inside a code span literal ([`802340e`](https://github.com/jrollin/cartog/commit/802340ebd317eb456e1c729b2388a35528406d3f))
- **mcp**: Do not report an unsearched fan-out as a no-match ([`13882f1`](https://github.com/jrollin/cartog/commit/13882f10ebb100b168497a7c0cd09095a16e0d18))
- **site,mcp**: Whole-tree deploy checkout, envelope budget, multi-tick spans ([`01d3453`](https://github.com/jrollin/cartog/commit/01d345378349b9325769a2627bb015bc3b0a3b9a))
- **registry**: Three README-parsing bugs that lost the description ([`df2cd96`](https://github.com/jrollin/cartog/commit/df2cd963863f651311f52e4cb627981fd4f8a7cd))
- **registry**: Keep quarantine on the write path, and stop overselling it ([`7001c9f`](https://github.com/jrollin/cartog/commit/7001c9f24d7f1f29958e247824584f63ce3917de))
- **registry**: Merge a duplicate row's counts before dropping it ([`2052a6a`](https://github.com/jrollin/cartog/commit/2052a6a1a3ef2ca4574d8c04d12a5f40a304b287))
- **registry**: Complete the void-element list, and unskip the drift tests ([`abdf83d`](https://github.com/jrollin/cartog/commit/abdf83d7646ed4cb7497b0103659004ece197589))
- **search**: Expand a bare `~`, and delete the unreachable cap branch ([`acebac1`](https://github.com/jrollin/cartog/commit/acebac151234b05ef6fe49fee9e7ef9fddb55d8f))
- **search**: Stop blaming the filter, and expand `~` by path component ([`bdfa483`](https://github.com/jrollin/cartog/commit/bdfa483c306a96f4181acbda596017b06dc52104))
- **registry**: Infer a description from a blockquote tagline ([`221d8cc`](https://github.com/jrollin/cartog/commit/221d8cc275c63e3c826a4cea2d2b659c95554639))
- **registry**: End a rejected quote's skip at the next block, not the blank line ([`f8cbd4e`](https://github.com/jrollin/cartog/commit/f8cbd4ecdf5812285bceee4c5a39eb7eadca6186))
- **mcp**: Let the server see the plugin pin, and surface drift once ([`002b47a`](https://github.com/jrollin/cartog/commit/002b47ab08b220957d0dee67631ab7d82171dcd5))
- **hooks**: Converge a drifted binary, and tell the user once ([`54bef6c`](https://github.com/jrollin/cartog/commit/54bef6c702dd63585298a47ce21180115b6840a8))
- **doctor**: Point cargo installs at the command that works ([`5ee3242`](https://github.com/jrollin/cartog/commit/5ee32424837625e0b77e85741c491a7d1257dfc6))
- **hooks**: Address review, and stop the notice racing its own arm ([`bb2ead8`](https://github.com/jrollin/cartog/commit/bb2ead8a12570086440a571037b4dfcd921681f2))

### Documentation

- **agents**: Record the site contract and the one-page decision ([`b767ce3`](https://github.com/jrollin/cartog/commit/b767ce34d891934eb3e4b528649de65058f8bde6))
- **mcp**: Name both opt-in cross-project tools consistently ([`9ed9ac9`](https://github.com/jrollin/cartog/commit/9ed9ac9850fff99fe471af899e63a7eed324a929))
- **readme**: Index the two docs missing from the Diataxis tree ([`f4adaeb`](https://github.com/jrollin/cartog/commit/f4adaeb9ceddc3965b598a3de2769664d12d3bc3))
- Describe the drift notice and the startup arm ([`ab0f9ad`](https://github.com/jrollin/cartog/commit/ab0f9ad551f945df4e145503b279b44f66425a45))

### Features

- **doctor**: Add version, paths, and lsp checks (#178) ([`e838974`](https://github.com/jrollin/cartog/commit/e8389747fce778e0893fe54bbf7b7d975d069dad))
- **languages**: Whole-file component symbol for SFCs + React fixture (#179) ([`6fc3086`](https://github.com/jrollin/cartog/commit/6fc30862b248600d6484a43466288f47d736e5e8))
- **db**: Expose the embedding fingerprint metadata keys ([`8354c69`](https://github.com/jrollin/cartog/commit/8354c691b690a65c2bf09d78c6e5ec773cb529a5))
- **registry**: Projects.sqlite, write hooks, and cartog projects ([`7d17a80`](https://github.com/jrollin/cartog/commit/7d17a8060035c6bfe54d3ba779dfbcc3580a6f67))
- **mcp**: Cartog_list_projects, the 17th MCP tool ([`ccc8852`](https://github.com/jrollin/cartog/commit/ccc8852dfedd67efab332b7fdc4b95f41d341fb0))
- **registry**: Self-populated project description via [project] config and README ([`21fdffa`](https://github.com/jrollin/cartog/commit/21fdffac2a51602de7d8fe28d3d8cd099b85fba4))
- **projects**: Backfill an existing index with `projects add` and `scan` ([`f9c9b32`](https://github.com/jrollin/cartog/commit/f9c9b32c8623adc2c058e9ca90a68eca013d7a1a))
- **search**: Federated symbol search across the machine's other projects ([`60c6c54`](https://github.com/jrollin/cartog/commit/60c6c54ff7e05b590797eeb899835e16a2dae7ae))
- **mcp**: Make the cross-project tools opt-in via --federated ([`6a9f344`](https://github.com/jrollin/cartog/commit/6a9f34402350e825996d7c9ced1deace467ded67))
- **site**: Lead with the mechanism, and serve the docs to agents ([`96eff27`](https://github.com/jrollin/cartog/commit/96eff273b3872726e225aac365d3f51e7ba26c17))

### Refactor

- **registry**: Extract state helpers into cartog-registry ([`8921441`](https://github.com/jrollin/cartog/commit/8921441b136b9a8708554d02b8bb5ac5279d24d6))
- **docs**: Replace employer-shaped example names with generic ones ([`bd62d23`](https://github.com/jrollin/cartog/commit/bd62d239824b1e192165d7d5f6ab67fa10466c88))

### Testing

- **search**: Cover the zero-candidate fan-out path end to end ([`dc5c4e0`](https://github.com/jrollin/cartog/commit/dc5c4e0a2657363c6a79f0fcc0b7ad828dd0ac20))

## [0.33.0] - 2026-08-28

### Bug Fixes

- **languages**: Assert the parse-cancel mechanism, not a grammar's slowness ([`d7d9429`](https://github.com/jrollin/cartog/commit/d7d942913895312c3240eec78cc0fa8d042a295d))

## [0.33.0] - 2026-08-28

### Bug Fixes

- **deps**: Bump h2 to resolve RUSTSEC-2026-0258 (#161) ([`1687822`](https://github.com/jrollin/cartog/commit/16878222f6ad27b1a3dd6bd58fbac7385329afc0))
- **site**: Npm audit fix — resolve 6 of 10 advisories, lockfile only (#162) ([`ca028b9`](https://github.com/jrollin/cartog/commit/ca028b90bba3c2837e3b455595ab26bf76ffb103))
- **mcp**: Drop unused `rmcp::model::*` glob imports (#163) ([`581d408`](https://github.com/jrollin/cartog/commit/581d4083316d2a8622ebc2bfa302415cddb9bcde))
- **config**: Honor `[reranker] enabled`, reject unknown keys per section (#169) ([`3e2950a`](https://github.com/jrollin/cartog/commit/3e2950a29af6f4ff18683059c23a35ed6b9d67b0))
- **vscode**: Npm audit fix — clear the 3 remaining high advisories (#173) ([`b056be8`](https://github.com/jrollin/cartog/commit/b056be86b21ea1234cdeaa603fc85db6ad78be4a))
- **config**: Derive index consent from file presence, not parse success (#175) ([`3d11f37`](https://github.com/jrollin/cartog/commit/3d11f37cef38257881b38b64f1e6bf7bb2afc6d6))
- Config-salvage convergence, degraded banner, reranker lock placement, consent unification (#177) ([`573374b`](https://github.com/jrollin/cartog/commit/573374bde664d77ddb46cbd1aef7c1632d8125c1))

### Build

- **deps**: Bump astro and astro-pagefind in /site (#168) ([`557a4cb`](https://github.com/jrollin/cartog/commit/557a4cbfb9ed4318acf6d6f8fa9a995003f1616d))
- **deps**: Bump undici from 7.28.0 to 7.29.0 in /editors/vscode (#164) ([`1c25c7a`](https://github.com/jrollin/cartog/commit/1c25c7a510d80b336f7865fd85507248747d7829))
- **deps**: Bump js-yaml from 4.2.0 to 4.3.2 in /editors/vscode (#165) ([`a6fed85`](https://github.com/jrollin/cartog/commit/a6fed8547974bea16a947535821db34cd13d32ed))

### Documentation

- Finish the `[reranker] enabled` sync and clear a doc-link warning (#176) ([`b67215a`](https://github.com/jrollin/cartog/commit/b67215a3c91355a7be77e4a82ca10edccf393296))

### Performance

- **mcp**: Build the cross-encoder on first query, not at server start (#174) ([`bf19c43`](https://github.com/jrollin/cartog/commit/bf19c434f92db625e8e758fdec406a233b26694b))

## [0.32.2] - 2026-08-05

### Bug Fixes

- **self-update**: Size the peer wait by which lock is blocking ([`83fb13b`](https://github.com/jrollin/cartog/commit/83fb13bbc40628a4302e884a16420dc646199c5b))
- **self-update**: Name a foreign lock in the exit-6 diagnostic ([`3ff9b2b`](https://github.com/jrollin/cartog/commit/3ff9b2b7f4af3fc817bb3cfb9c2e3af791ab338c))

## [0.32.1] - 2026-07-26

### Bug Fixes

- **vscode**: Run init before index so a fresh repo can be set up ([`28ec4f9`](https://github.com/jrollin/cartog/commit/28ec4f99402d79b07d4d5155523066951814b07a))

### Miscellaneous

- **vscode**: Generate the extension changelog on release ([`c6a3a1e`](https://github.com/jrollin/cartog/commit/c6a3a1ecf2b0a51f56cdb55d19ccc0d813f0629f))

## [0.32.0] - 2026-07-26

### Bug Fixes

- **lang**: Extract nested C enums and C++ function-pointer members ([`584e205`](https://github.com/jrollin/cartog/commit/584e2058f637c093f1ce09485e3365493664766b))
- **lang**: Rust enum variants inherit the enum's visibility ([`39cc85b`](https://github.com/jrollin/cartog/commit/39cc85b98222ade0f9b2ab0549c9a2ebdd0ad05c))
- **rag**: Stop test bodies crowding out code in semantic search ([`49791f8`](https://github.com/jrollin/cartog/commit/49791f8f9dabfd62cc373097a209bf421142d6a0))

### Documentation

- Sync remaining C/C++ counts flagged in review ([`24448f2`](https://github.com/jrollin/cartog/commit/24448f25cb8239fd6f5d1d9878d52c0afb4ccfd5))
- **rag**: Re-attach doc blocks orphaned by the search refactor ([`44161af`](https://github.com/jrollin/cartog/commit/44161af2bd0ef893981921bcdb30dfed646f951f))

### Features

- **lang**: Add C and C++ support (17th and 18th languages) ([`8589662`](https://github.com/jrollin/cartog/commit/858966270cc21c44dd91aebf20839786538d4c33))
- **lang**: Add EnumMember and Macro kinds, fix extraction gaps ([`643d80e`](https://github.com/jrollin/cartog/commit/643d80eb8534e57cffa9cdfe2e1fbaaed09f0476))
- Detect test code and demote it in search ranking ([`9bbdc78`](https://github.com/jrollin/cartog/commit/9bbdc789328a661642e8317e3d6bd1c2748ed0c3))

## [0.31.1] - 2026-07-22

### Bug Fixes

- **mcp**: Bound tool responses at the element level, keep structuredContent ([`226a075`](https://github.com/jrollin/cartog/commit/226a0757e5c835af6d4058f53f4b1ce33d1960d2))
- **mcp**: Reserve headroom so structuredContent stays under the cap ([`bb38778`](https://github.com/jrollin/cartog/commit/bb3877866c6995c4aa2943f1e69cda2362a84be5))

## [0.31.0] - 2026-07-16

### Bug Fixes

- **lang**: Address Copilot review on C# extractor and hierarchy query ([`6b7128e`](https://github.com/jrollin/cartog/commit/6b7128e6b4fc8630a5159b7d79ddb046c964a0c0))

### Features

- **lang**: Add C# extractor and detection ([`06e87cf`](https://github.com/jrollin/cartog/commit/06e87cf774f12a0c6e6142225870b5245ce5f9ee))
- **lang**: Add csharp-ls LSP server spec and Docker image ([`36d5510`](https://github.com/jrollin/cartog/commit/36d551032befcb34e9244dd81d379c04b3fa130c))

### Miscellaneous

- **plugin**: Enrich Claude plugin manifest metadata ([`43aa5f4`](https://github.com/jrollin/cartog/commit/43aa5f46905dd93a3609345d849e95e937ac1941))
- Unblock CI — bump crossbeam-epoch, fix clippy 1.97 lint ([`e509e16`](https://github.com/jrollin/cartog/commit/e509e166318031d4358e95c56d0bd9d97c10a8c5))
- Add .coderabbit.yaml to exclude generated data from review ([`75afcde`](https://github.com/jrollin/cartog/commit/75afcdeadc3d35f7e76b2f9f7538fd6fc99b2ff5))
- **site**: Use the official C# logo for the brand-mark chip ([`aef96a8`](https://github.com/jrollin/cartog/commit/aef96a8beeeb501657223fa3c9b6dc2aa9e7b989))

### Testing

- **bench**: Add webapp_csharp fixture, ground truth, and scenario wiring ([`1708c08`](https://github.com/jrollin/cartog/commit/1708c0814aa754b2a89bd5a124c0c38f140bb07e))

## [0.30.3] - 2026-07-06

### Bug Fixes

- **lsp**: Abort drain when a live server never replies ([`e54b2af`](https://github.com/jrollin/cartog/commit/e54b2af20b46828907d973f609e7bbfe3d7544aa))
- **lsp**: Bound the client write path against a server that stops reading stdin ([`63f471d`](https://github.com/jrollin/cartog/commit/63f471d7ee5bd56ee52262629f3e5cb29688583b))
- **lsp**: Mark column-unlocatable edges unresolvable to stop zombie re-walks ([`c3f9e09`](https://github.com/jrollin/cartog/commit/c3f9e098a8472e500bd0618d34b6260378b8805c))
- **db**: Resolve ::-qualified call targets without breaking namespaced-name storage ([`6828077`](https://github.com/jrollin/cartog/commit/682807756b048b014de3cd713a2ad737511762d1))

### Build

- **deps**: Ignore quick-xml DoS advisories with no upstream fix ([`a1c5644`](https://github.com/jrollin/cartog/commit/a1c5644820c68cf6908103a3a63f6db2d13606e4))

### Miscellaneous

- Gitignore local .claude/ directory ([`cfa51ae`](https://github.com/jrollin/cartog/commit/cfa51ae384233fd6d95c03929c14b4aad2bc9ef9))
- **bench**: Add RAG relevancy baseline snapshot (2026-07-06) ([`bb54427`](https://github.com/jrollin/cartog/commit/bb544278ae448b1f60917ccebe09c06ef3f66274))

## [0.30.2] - 2026-06-29

### Bug Fixes

- **consent-gate**: Address review findings + CI regression ([`b3f9740`](https://github.com/jrollin/cartog/commit/b3f9740ec30dfebc5963c13b9789e8137d1e3b2c))

### Documentation

- **agents**: Document claude plugin validate command ([`8ff6e65`](https://github.com/jrollin/cartog/commit/8ff6e65164f6d5c24a61dce36b5170d99f1e5138))

### Features

- Gate index/DB creation on consent (no .cartog.toml ⇒ no .cartog/) ([`d78d148`](https://github.com/jrollin/cartog/commit/d78d14854de53e2990de1991202f228e984eccaf))

## [0.30.1] - 2026-06-26

### Features

- **vscode**: Offer in-editor cartog install when binary is missing ([`59efad7`](https://github.com/jrollin/cartog/commit/59efad7b14e1ce5f05e88e30504d94ff3c8ec9f1))

### Miscellaneous

- Migrate docs/scripts to www.cartog.dev and consolidate install.sh ([`080bc97`](https://github.com/jrollin/cartog/commit/080bc977e77f28e6e654e58960f047e6941fce75))

## [0.30.0] - 2026-06-25

### Bug Fixes

- **deps**: Bump quinn-proto to 0.11.15 (RUSTSEC-2026-0185) ([`a424069`](https://github.com/jrollin/cartog/commit/a4240695f7981500acaa50bd079efff4ec8ef905))

### Documentation

- Apply Diataxis framework to docs/ ([`6ab2134`](https://github.com/jrollin/cartog/commit/6ab21343f7fc9cd75ed45b61561dd64cfe922d7e))
- Fix review findings from PR inline comments ([`966c5a6`](https://github.com/jrollin/cartog/commit/966c5a691bd1aec99c1016d9f36ef9b9a9d3514e))
- **config**: Complete [rag] keys and env vars table ([`604cb4d`](https://github.com/jrollin/cartog/commit/604cb4d9905f6ae725f33290dfcee1d005b47f7a))
- Improve clarity and structure for newcomers, users, and contributors ([`dc55531`](https://github.com/jrollin/cartog/commit/dc555314f9595ffff2faf2b12b801434ddf3b6a6))
- Sync Demo section workflow with rewritten demo.tape ([`971ffb3`](https://github.com/jrollin/cartog/commit/971ffb379fcb3ecad74b9d0e64b7a1ba7cfbaa83))

### Features

- **vscode**: Ship MCP-server-provider extension ([`ef8355e`](https://github.com/jrollin/cartog/commit/ef8355e23313678a1d3bf4b06c27868a619a64fb))

### Miscellaneous

- Remove docs/launch/ and add to .gitignore ([`28430b7`](https://github.com/jrollin/cartog/commit/28430b744ddc4e289f667e19477032da4234bdc6))

## [0.29.4] - 2026-06-19

### Bug Fixes

- **self-update**: Converge deferred updates at SessionStart ([`be0f86d`](https://github.com/jrollin/cartog/commit/be0f86dee19008eb4ad689d5b61c12a977b07942))
- **self-update**: Correct B0 marker comment and harden its test ([`b90bab8`](https://github.com/jrollin/cartog/commit/b90bab8f73ccc2d295112a26da0f5ff21fd6cde4))

### Documentation

- **updates**: Fix heading level for Flow section (MD001) ([`3f9c1e8`](https://github.com/jrollin/cartog/commit/3f9c1e8b7bcd3cbae36446de51d3f70a3e2c72db))

## [0.29.3] - 2026-06-18

### Bug Fixes

- **languages**: Bound parsing and AST-walk recursion to prevent stack-overflow aborts ([`e08e7ae`](https://github.com/jrollin/cartog/commit/e08e7ae5e9f01cbc4b304aa523645665aa56a512))

### Documentation

- **agents**: Harden Rust quality bar and align contributor gate with CI ([`c29db4f`](https://github.com/jrollin/cartog/commit/c29db4f450e005c462c9ec6f2b669b4efca09184))
- **db**: Add # Safety note to sqlite-vec registration; fix unsafe claim ([`90ace08`](https://github.com/jrollin/cartog/commit/90ace0848954d813600a95077b10350a07894d58))

### Features

- **db**: Add error context to public query methods ([`9593f25`](https://github.com/jrollin/cartog/commit/9593f259773287c802057f8a98aa037168e57a5d))

### Miscellaneous

- **ci**: Point gitleaks allowlist at the moved redaction fixtures ([`8aa60aa`](https://github.com/jrollin/cartog/commit/8aa60aa916db126870f15e90ce96a4e325240402))
- **deps**: Bump rusqlite 0.39 -> 0.40 (bundled SQLite 3.53.2) ([`d7d0a2e`](https://github.com/jrollin/cartog/commit/d7d0a2e07d4c6d04ece7a5a5220dc2070645552c))

### Refactor

- **cli**: Split commands/mod.rs into per-domain modules ([`f7743b7`](https://github.com/jrollin/cartog/commit/f7743b70964ac11a9773c2252656ebecdbeb57d0))
- **db**: Extract cartog-db test module into focused files ([`dc27937`](https://github.com/jrollin/cartog/commit/dc279375bf9e3fc2c17b4129cc3264b0b05df076))
- **mcp**: Extract MCP param/result structs into types.rs ([`a4b0a51`](https://github.com/jrollin/cartog/commit/a4b0a519ecef8eaad4b92a389a7d0fc35308f89c))
- **mcp**: Extract cartog-mcp test module into focused files ([`b7345af`](https://github.com/jrollin/cartog/commit/b7345af78a4412f578a8604092f83aab8554b86d))
- **cli**: Split config.rs into a config/ module directory ([`5bfaa68`](https://github.com/jrollin/cartog/commit/5bfaa683ab886716962769dddd92b7c3227bd5fb))
- **cli**: Split ide.rs into an ide/ module directory ([`8671958`](https://github.com/jrollin/cartog/commit/86719588705c705fb2731411a859670057943b5a))
- **cli**: Split self_cmd.rs into a self_cmd/ module directory ([`f7a8383`](https://github.com/jrollin/cartog/commit/f7a838391832cbc8d4f79190fab724fcac0420ea))
- **mcp**: Split the tool_router impl into per-domain tools/ modules ([`ab56691`](https://github.com/jrollin/cartog/commit/ab56691a7d6190039a21965fa7d32472c02675dd))
- **indexer**: Extract cartog-indexer test module into focused files ([`5b67f45`](https://github.com/jrollin/cartog/commit/5b67f45d3d80ab69f080114b6c87c1d7229d4083))
- **indexer**: Decompose index_directory into phase functions ([`5f76349`](https://github.com/jrollin/cartog/commit/5f7634909164f091b0cb45661b74304af95e20ac))

### Testing

- **rag**: Cover 3-source RRF merge and tie-score behavior ([`c0b65f6`](https://github.com/jrollin/cartog/commit/c0b65f6c2a12a1e6d04f8f412b6328f4e72df68c))
- Address review findings on the split test + ide modules ([`834e8d3`](https://github.com/jrollin/cartog/commit/834e8d35a7509c3b99a5ab01a3c41247e4df48da))
- **indexer**: Cover whole-tx rollback and cross-file symbol accumulation ([`ef4c5e4`](https://github.com/jrollin/cartog/commit/ef4c5e46610d85197af1a24cb5a4b36103fea28d))

## [0.29.2] - 2026-06-17

### Documentation

- **tech**: Document token-savings accounting method and always-on rationale ([`baf0c12`](https://github.com/jrollin/cartog/commit/baf0c12b7291777ce29d9ab3bd5900c15f9643eb))

### Features

- **version**: Show git-describe build string in --version and self version ([`fffdb53`](https://github.com/jrollin/cartog/commit/fffdb5352486d88e4f503d49cb171986f0c107bc))
- **index**: Configurable parse-pool size via --jobs/CARTOG_JOBS/[index] jobs ([`4129e31`](https://github.com/jrollin/cartog/commit/4129e3165d3be01d962dec3a367c2a924969028a))
- **rag**: Bounded concurrent network-embed for ollama/openai (gated) ([`0ba7aa0`](https://github.com/jrollin/cartog/commit/0ba7aa074d8c36d2d71b74cef1323095aac84863))
- **lsp**: Resolve per-language LSP servers concurrently in the indexer pass ([`024ad99`](https://github.com/jrollin/cartog/commit/024ad9903def8dcb615a2eb76ca2227db90f400b))

### Refactor

- **lsp**: Split LSP drain from DB apply (no behavior change) ([`e7296e0`](https://github.com/jrollin/cartog/commit/e7296e084e0559bb203d352274332a2b2e5d9cbb))
- **lsp**: Move drain/apply split to resolve.rs + unit-test the gates ([`4a227ed`](https://github.com/jrollin/cartog/commit/4a227ed0bbbf18978b8a4a04f5d5ba5e35a34619))

## [0.29.1] - 2026-06-16

### Bug Fixes

- **index**: Address review — watcher ancestor excludes, doc/site sync ([`4cd098e`](https://github.com/jrollin/cartog/commit/4cd098eaa2fb7306b765f5516410546aa2950de6))

### Features

- **index**: Add [index] exclude path globs ([`1642c8e`](https://github.com/jrollin/cartog/commit/1642c8e3a53d705cccbdfe4a441d849573412038))
- **index**: Honor .gitignore via the ignore crate ([`1a86382`](https://github.com/jrollin/cartog/commit/1a8638232d1ef9aa49839249ba97900f0e692fc6))
- **mcp**: Enforce strict-increase progress notifications + e2e test ([`223e6a6`](https://github.com/jrollin/cartog/commit/223e6a6f5f890de074415c4af9095d0a9cc08f6d))
- **site**: Add docs search (Pagefind) + mobile-friendly fixes ([`60f93e7`](https://github.com/jrollin/cartog/commit/60f93e7220503d910ba0eed7f90221b818d81752))

## [0.29.0] - 2026-06-15

### Documentation

- Add article 5 (MCP server) to README and site articles section ([`809702e`](https://github.com/jrollin/cartog/commit/809702e61539f7b53aa691c76b507be74a677084))
- **architecture**: Add concurrency model explainer ([`26cafc5`](https://github.com/jrollin/cartog/commit/26cafc5580a155053ce5b38c29a5c0fb995e8eda))

### Miscellaneous

- **bench**: Gitignore webapp_kt Eclipse/Buildship artifacts ([`9c5aa2f`](https://github.com/jrollin/cartog/commit/9c5aa2f11490e411456ceb992495d55b35f57d51))

### Performance

- **remote**: Stream-hash pull in a single pass (#69) ([`e534ebc`](https://github.com/jrollin/cartog/commit/e534ebc67d68ff51060f50d71c3de604212d60ca))
- **db**: Index refs/impact-anchor edge lookups via target_id IN-subquery ([`93e9d55`](https://github.com/jrollin/cartog/commit/93e9d551f1d5d55898f843fca9b196ef2d7d3b2c))
- **db**: Split impact() recursive OR into two indexed arms ([`7c851da`](https://github.com/jrollin/cartog/commit/7c851daa3a195ad7c1e1b0d1a2788d9eabc9acd7))

### Testing

- **lsp**: Cover auto-response id echo ([`7aad778`](https://github.com/jrollin/cartog/commit/7aad7788452d08b7e244da2a66971973bbd5a1d2))

## [0.28.0] - 2026-06-12

### Bug Fixes

- **lsp**: Deflake request_batch disconnect test ([`ffa544a`](https://github.com/jrollin/cartog/commit/ffa544ad07e7034ce6303d6771bb0e2c304f7b57))
- **sfc**: Address PR review — drop dangling edges, harden images, sync docs ([`b76dba2`](https://github.com/jrollin/cartog/commit/b76dba2f94505346164ab6904a0d80c3327138a3))

### Documentation

- Position cartog vs embedding-search tools (symbols, not chunks) (#123) ([`6de9cac`](https://github.com/jrollin/cartog/commit/6de9cac90475a6f91378b00445ad51f5cca407ec))
- Document SFC support + add React/Vue/Svelte/Astro frameworks axis ([`57acacb`](https://github.com/jrollin/cartog/commit/57acacbe263724d1a70f2de76afc8c8e25940868))

### Features

- **progress**: Live file/edge counters for indexing phases (#117) ([`18ccdeb`](https://github.com/jrollin/cartog/commit/18ccdebff615ca32ea2c14b8cb936a24123fd4cd))
- Make indexing cancellable with Ctrl-C (index + rag index) (#120) ([`aada12f`](https://github.com/jrollin/cartog/commit/aada12fc1b53670ccb5f48901824f7f1eb1bd0cb))
- **output**: Add --compact JSON mode + MCP compact-by-default (#122) ([`74a2754`](https://github.com/jrollin/cartog/commit/74a2754a23a04a4451138bc99cc5ead326f6e274))
- **languages**: Index Vue/Svelte/Astro SFCs + React JSX-usage edges ([`9797312`](https://github.com/jrollin/cartog/commit/97973126a03a5fb846fb3c1a153bd0cb1c3d7bc9))
- **lsp**: Add Vue/Svelte/Astro language-server specs + Docker images ([`3bdc529`](https://github.com/jrollin/cartog/commit/3bdc5292b1b2cad9ae82a4029715554b57b2f6c4))

### Performance

- **lsp**: Pipeline definition requests in bounded windows (#118) ([`67b7129`](https://github.com/jrollin/cartog/commit/67b7129b02d7787c021133230aa770ad45de341d))
- **cli+mcp**: Warm LSP — fix MCP reopen regression, no-op catch-up, CLI peer-defer (#121) ([`d5d63be`](https://github.com/jrollin/cartog/commit/d5d63be02736ef502172d3b1ca0038147e41dd09))

### Testing

- **bench**: Add Vue/Svelte/Astro fixtures + ground truth + scenario wiring ([`38ebbd2`](https://github.com/jrollin/cartog/commit/38ebbd24493deff418fca90ad616c25cc69feb76))

## [0.27.1] - 2026-06-11

## [0.27.0] - 2026-06-11

### Bug Fixes

- **db**: Correct stale in_degree for symbols that lose an incoming edge ([`128d020`](https://github.com/jrollin/cartog/commit/128d020cd0f34bd61f8e477b122271472e93b649))
- **cli**: Hint when rag search returns FTS-only results without embeddings ([`b368c3a`](https://github.com/jrollin/cartog/commit/b368c3af2fad865496e594299c4b135caedefced))
- **db**: Resolve PHP namespace-qualified inherits edges and surface them in hierarchy ([`5309b86`](https://github.com/jrollin/cartog/commit/5309b86195a1ebb8d5d59213f0420603904e8fe0))
- **indexer**: Refuse to empty a populated index when the walk finds no files ([`2400ce6`](https://github.com/jrollin/cartog/commit/2400ce6a0a1c77df3d4bbf4a52eb83e39f07db8f))
- **cli**: Align help text with behavior, split short/long help ([`acb3448`](https://github.com/jrollin/cartog/commit/acb3448d15448ad58268d6f2b70b4c7a83df3bb5))
- **remote**: Hold peer locks for the whole pull, closing the TOCTOU window ([`292461b`](https://github.com/jrollin/cartog/commit/292461b8038199910daf8f1583fe019432fbbb5b))

### Documentation

- **README**: Update intro, add TOC and link to articles ([`83fddaf`](https://github.com/jrollin/cartog/commit/83fddaf46900b3ed5b1913d1c1b18816c70208db))
- **site**: Add Articles section linking blog series ([`11330fa`](https://github.com/jrollin/cartog/commit/11330fa6689556e23f8be4fad01ae65bfc29c29d))
- **usage**: --force pull only skips peer locks when a peer is already live ([`2668b67`](https://github.com/jrollin/cartog/commit/2668b6730b2cc7436e46f6d2df059c131676dba1))
- Sync command count to 27 and document empty-index guard ([`203385e`](https://github.com/jrollin/cartog/commit/203385ece1d34c43f801b36a7c34d22982b16447))

### Features

- **benchmarks**: Add ContextBench retrieval-eval adapter (Mode A) ([`58edd4f`](https://github.com/jrollin/cartog/commit/58edd4f4e8af272a36864b47a9d197c999b6f4d7))
- **benchmarks**: Contextbench results, FTS ablation, adapter cache hardening ([`ff812ec`](https://github.com/jrollin/cartog/commit/ff812ec1c72948e99fd3104697de6454fcda701f))

### Performance

- **db**: Composite edges(kind, target_name) index for tier-2 resolution ([`a6dc536`](https://github.com/jrollin/cartog/commit/a6dc536992fc3c2cc8fd9fa3ca82a2206abb9d89))
- **db**: Planner stats + heuristic-exhausted seal; scaling-regression bench (#110 deferrals) (#114) ([`22cfe6e`](https://github.com/jrollin/cartog/commit/22cfe6e315dca0afb53e66b03f34856372171957))
- **db**: Eliminate two O(edges^2) terms in indexing (#115) ([`1f3544d`](https://github.com/jrollin/cartog/commit/1f3544d07b13a14388022a4ded1312c2adaac359))

## [0.26.0] - 2026-06-07

### Bug Fixes

- **bench**: Correct Docker build context, guard override write, fix strict-mode docs ([`87bf576`](https://github.com/jrollin/cartog/commit/87bf576e46a583d8d681705c611a00b3a3b54323))
- **lsp**: Send processId=null to override servers so they survive in containers ([`aec7da9`](https://github.com/jrollin/cartog/commit/aec7da972b1dc341ad4db367e5d05ed5c9f817a6))
- **bench**: Repair and pin check-kt — dead image, fixture, offline reproducibility ([`fcd0210`](https://github.com/jrollin/cartog/commit/fcd0210977f2ab19050807ddec44bef01850ea82))
- **tla**: Guard python3 and reap generated artifacts in the TLA+ harness ([`2eaf44f`](https://github.com/jrollin/cartog/commit/2eaf44ff828abcc8c6b15b9e65bfb919fb56ab7d))
- **core,db**: Make symbol_id injective via leaf-name separator escaping ([`1f7fbe8`](https://github.com/jrollin/cartog/commit/1f7fbe8f0b4189ea2e19109b96ad70ab3dd13ecf))
- **db**: Back up the index before the v6→7 destructive migration ([`7a3fab6`](https://github.com/jrollin/cartog/commit/7a3fab664467877e4a2052d22aa827c3d18b6ac0))

### Documentation

- **tla,bench**: Address PR review — fence tags, comment accuracy, harness safety ([`3c03a4d`](https://github.com/jrollin/cartog/commit/3c03a4d1c608bf2bbc51d8079a8c1147744b2baf))

### Features

- **lsp**: Config-driven LSP command override + reproducible benchmarks ([`8113bfa`](https://github.com/jrollin/cartog/commit/8113bfafa0d2c31c5a6c70ae82df285cec2d1eaa))
- **bench**: Docker LSP images for all 10 languages + `--docker-lsp` mode ([`1adc207`](https://github.com/jrollin/cartog/commit/1adc207227ab2fc12f834d5df8437830bd94343f))

### Miscellaneous

- **lsp**: Mark LspManager::new/with_overrides #[must_use] ([`cd02e0a`](https://github.com/jrollin/cartog/commit/cd02e0ab1c135b911e6528bfe512339baa320c84))

### Refactor

- **bench**: Rename run.sh to token_savings.sh, share fixture filter ([`8fc5ba5`](https://github.com/jrollin/cartog/commit/8fc5ba596f235409a3b80ca98e1fb888a8828323))

### Testing

- **bench**: Add edge-resolution rate harness across 10 languages ([`791b020`](https://github.com/jrollin/cartog/commit/791b020f778060984b05818c2d658022004d5d57))
- **verification**: Add TLA+ specs + Loom model for the concurrency protocols ([`56b0fb5`](https://github.com/jrollin/cartog/commit/56b0fb5f13c91783c0368932b6be5b78cde56ac7))
- **skill**: Pin ensure_indexed test stdin to non-TTY ([`6c569ec`](https://github.com/jrollin/cartog/commit/6c569ec8c059b8d6708423cd94b44d31321bfc06))
- **indexer**: Property-based tests for redactor and merkle diff ([`7eae6ee`](https://github.com/jrollin/cartog/commit/7eae6eedf6f458fd5de1e1b668b16c18f5783684))
- Property-based tests for truncation, extractors, merkle hashing, watch slot ([`70a959f`](https://github.com/jrollin/cartog/commit/70a959f2ef4f7bfc09a35bcd3e791b78c5cca8e9))
- De-flake property tests, fix overclaims, raise CI proptest cases ([`bbf5867`](https://github.com/jrollin/cartog/commit/bbf5867c69de497ebd76310368a8118e9f3d62ac))
- **db,core**: Broaden v6→7 backup check + escaping/wipe regression coverage ([`220152d`](https://github.com/jrollin/cartog/commit/220152d810d9b277c5b7e358093006c805f493e7))

## [0.25.1] - 2026-06-06

### Documentation

- **crates**: Render READMEs on docs.rs + feature-flag badges ([`ae99a38`](https://github.com/jrollin/cartog/commit/ae99a3884e7adf15088ebe35d9bb92e09ccc1833))
- **crates**: Sync crate READMEs with code, fix broken intra-doc links ([`d75813e`](https://github.com/jrollin/cartog/commit/d75813ee416ba87e914a92605fcb6dcd58b2a81f))
- **crates**: Address PR review on docs.rs READMEs ([`91e2fa6`](https://github.com/jrollin/cartog/commit/91e2fa6add974e3d7bb72b9fd5f1f3e4eb6d732b))

## [0.25.0] - 2026-06-05

### Bug Fixes

- **rag**: Address openai provider review comments ([`b6b69c5`](https://github.com/jrollin/cartog/commit/b6b69c5354655d74fe4d3b38fa8cead206f22a97))
- **rag**: Address PR review on watch auto-embed ([`844a5be`](https://github.com/jrollin/cartog/commit/844a5be400fba66a51cd689ff031941e0ed83a6a))

### Documentation

- **rag**: List openai provider on landing page and structure.md ([`c9be133`](https://github.com/jrollin/cartog/commit/c9be13332f94214740d4abc7a87f9ab18840da2e))
- **rag**: Document auto_embed in init template + README, tidy env table ([`7f962e3`](https://github.com/jrollin/cartog/commit/7f962e3e33a637ed818183df327901adcb0cadbf))

### Features

- **rag**: Add generic OpenAI-compatible embedding provider ([`94c3d58`](https://github.com/jrollin/cartog/commit/94c3d5822dc0dfbf53482653c1e6f734eaffd0c3))
- **rag**: Auto-embed under watch without --rag, fix edited-symbol embedding drift ([`fdc02ad`](https://github.com/jrollin/cartog/commit/fdc02ad14cb12d33560c85f1193693e3b142c804))

## [0.24.0] - 2026-06-05

### Bug Fixes

- **db**: Skip migration ladder on a freshly-bootstrapped database ([`47f07f3`](https://github.com/jrollin/cartog/commit/47f07f357f82666a5c9cc705c9056087123c9d7a))
- **languages**: Emit placeholder symbol for Swift extension of external type ([`ea6d8ad`](https://github.com/jrollin/cartog/commit/ea6d8ad2bdfca29bd34620ec4153cc0f3e79882a))
- **rag**: Surface code for prose queries by filtering kind at retrieval ([`5a3fd93`](https://github.com/jrollin/cartog/commit/5a3fd9380f7929abb6271c313856a3ebb5f62202))

### Documentation

- **rag**: Sync reranker model docs to jina-turbo default ([`81f58dd`](https://github.com/jrollin/cartog/commit/81f58dd930285e8b91ccceb89ef04d31ed1399f5))
- **rag**: Correct embedding/rerank config facts in docs + site ([`f1c89ad`](https://github.com/jrollin/cartog/commit/f1c89adf7670483ac49d38bee093f65a9da522bc))

### Features

- **rag**: Allow capping ONNX intra-op threads for local provider ([`e2ed63b`](https://github.com/jrollin/cartog/commit/e2ed63b820f7e9a8ee7d4d159f6723d82d7bca63))
- **rag**: Default reranker to jina-turbo + configurable [reranker] model [**BREAKING**] ([`131b10f`](https://github.com/jrollin/cartog/commit/131b10f904d5cac5ab630264c1d24451eacf6e30))

### Refactor

- **rag**: Add error context to kinded FTS + reuse kind_in_scope ([`63dd7e8`](https://github.com/jrollin/cartog/commit/63dd7e84faf3df931e099b4c84c1348e48b3fef6))

### Testing

- **remote**: Fix flaky sha256 mismatch in pull_refuses_non_cartog_sqlite ([`af48a1e`](https://github.com/jrollin/cartog/commit/af48a1e1107a4e3996d32fd9b8efd6f5a2c2dd96))

## [0.23.1] - 2026-06-04

### Bug Fixes

- **ide**: Add VS Code user scope, correct Antigravity path ([`409ac51`](https://github.com/jrollin/cartog/commit/409ac51bdd02e4034f0dab3dc802b5ac4e2b0990))

### Features

- **site**: Horizontal feature cards + fix mobile overflow ([`aa4f7f7`](https://github.com/jrollin/cartog/commit/aa4f7f7c54f9165cd27a369038881265df20080f))

## [0.23.0] - 2026-06-04

### Bug Fixes

- **release**: Generate changelog from explicit range before tagging ([`5296205`](https://github.com/jrollin/cartog/commit/5296205734e3af4bf6dfb96a52fbd8be2d7f4370))
- **ci**: Bound release notes by commit range instead of --latest ([`21faae2`](https://github.com/jrollin/cartog/commit/21faae230a74bc8f5e47a300684c0a5d3c3df4d9))

### Documentation

- **changelog**: Rebuild with correct per-release segmentation ([`79b3939`](https://github.com/jrollin/cartog/commit/79b3939528bf72fb4f370da4f4456c66ab32121b))

### Features

- **site**: Render --mermaid example outputs as diagrams ([`2c780ff`](https://github.com/jrollin/cartog/commit/2c780ff4978166e20fd3e1f50adf7b1fe84b697f))

## [0.22.0] - 2026-06-04

### Bug Fixes

- **mcp**: Make server tests independent of the ONNX embedding model ([`ef4743e`](https://github.com/jrollin/cartog/commit/ef4743ecff5e68a9d11ebfbc206a5474fa4ae46e))
- **agent-ux**: Address PR review findings on tier-1 tools ([`f878fe2`](https://github.com/jrollin/cartog/commit/f878fe2b59d75429f725526cc9b684533075bee9))
- **edges**: Persist resolution_state on edge insert ([`dbcaae8`](https://github.com/jrollin/cartog/commit/dbcaae8941568e8087efe942322bd2069c5a2192))
- **skill**: Surface SIGKILL-interrupted session-end updates via kill-safe marker ([`51384b6`](https://github.com/jrollin/cartog/commit/51384b6440d1242f745200d628370accb99952ee))
- **bench**: Address PR review on agent benchmark scripts ([`03866de`](https://github.com/jrollin/cartog/commit/03866de2f25a974bf043aba495213523a5229b4f))
- **bench**: Harden harness error paths, parsers, and eval reliability ([`b04a957`](https://github.com/jrollin/cartog/commit/b04a9573cb5137d02568ed99b5390755f45c2f24))
- **swift**: Address PR review — bench fairness, parameterized fixture queries, stale counts ([`1091ecb`](https://github.com/jrollin/cartog/commit/1091ecbcd80745f5fcb9f8f4db9ccac00c16dd35))
- **bench**: Add Swift 'actor' to scenario 02 grep baseline ([`8181a76`](https://github.com/jrollin/cartog/commit/8181a769d7cdfb2f616861b2bc86eab31365c38a))

### Documentation

- **skill**: Document trace/context tools and provenance ([`3447eee`](https://github.com/jrollin/cartog/commit/3447eee2239047421601caf309f2db0f0dd61b4e))
- **skill**: Clarify 14-served vs 13-readOnlyHint MCP tool counts ([`aaba1e9`](https://github.com/jrollin/cartog/commit/aaba1e9b4b7c7a368e0a3cbdca057dcde91990e4))
- Complete the "Adding a New Language" checklist ([`7b92a4c`](https://github.com/jrollin/cartog/commit/7b92a4c6a97828b97ecb52c2c6594ba2fea62679))
- **contributing**: Complete the add-a-language guide and fix missed Swift surfaces ([`c8c547d`](https://github.com/jrollin/cartog/commit/c8c547d6b8e6e041ab417a2ca321b1f945414478))
- Sync tool/command/language counts and sharpen positioning ([`c84da6a`](https://github.com/jrollin/cartog/commit/c84da6aa4136b680941ab17bb7ddada0e7aabc5e))
- **site**: Expand config docs, add troubleshooting, RAG hero stat ([`0a9245a`](https://github.com/jrollin/cartog/commit/0a9245a1d2efc9fd5d78d3330428e055cb7e6dbb))

### Features

- **agent-ux**: Add cartog_trace, cartog_context, staleness banners, onboarding ([`9e7fabd`](https://github.com/jrollin/cartog/commit/9e7fabdaf15ba32f2c6ae007df0903a3f0ef2598))
- **edges**: Record resolution provenance per edge ([`7a98ff9`](https://github.com/jrollin/cartog/commit/7a98ff939e792f6ef4396a2aaa4dac02ba96f0ca))
- **bench**: Add end-to-end agent-task benchmark ([`6b02627`](https://github.com/jrollin/cartog/commit/6b026273642bc6ff46d1335813a99fcd1d50a8dd))
- **bench**: Add --judge-model and persist archived results ([`38b4c42`](https://github.com/jrollin/cartog/commit/38b4c420f6c9871176d02a4bf8b8d4ac63327382))
- **bench**: Parallelize agent runs, add --no-embed, record first findings ([`6ab610c`](https://github.com/jrollin/cartog/commit/6ab610cd76f53f316f5bf06965ed1ad38694a29f))
- **bench**: No-prompt A/B, tool_breakdown, and cartog_context discoverability ([`6b713fe`](https://github.com/jrollin/cartog/commit/6b713fef4a0595295a7e8191017daef6d6c0f16d))
- **languages**: Add Swift extractor with fixtures, benchmarks, and LSP ([`95085f5`](https://github.com/jrollin/cartog/commit/95085f57cd84cbff86adc0f0b62d36c85933b49f))
- **lang**: Add Kotlin support ([`bddf491`](https://github.com/jrollin/cartog/commit/bddf4915aebff9e52bf31fd0a19cf1c2e9096c36))
- **ide**: Wire MCP config for Antigravity, Kiro, and Hermes Agent ([`c73c522`](https://github.com/jrollin/cartog/commit/c73c5224c2650d4508df88ba605ae51317837cda))
- **site**: Add logo SVGs for all languages and IDE clients ([`633b77b`](https://github.com/jrollin/cartog/commit/633b77ba0b016bd62617a1026f4653410caf968d))

### Testing

- **skill**: Fix routing eval harness, add context/deps scenarios, de-emphasize --no-lsp ([`9f757d2`](https://github.com/jrollin/cartog/commit/9f757d2fa28ced6c625a9bf4b2e5815196cdfd2f))

## [0.21.2] - 2026-06-02

### Documentation

- **site**: Note secret redaction in privacy copy ([`c67221c`](https://github.com/jrollin/cartog/commit/c67221cdfc99c52e2c405cfe418e3312dfe303c2))

### Features

- **indexer**: Redact secrets and skip sensitive files during indexing ([`f9c1363`](https://github.com/jrollin/cartog/commit/f9c13634b01847fafee49283f81c8ec5b77028ad))
- **site**: Add scroll-reveal, stat count-up, and card hover-lift ([`12c0aaf`](https://github.com/jrollin/cartog/commit/12c0aaf0aa3280c0de400fccfa4e342ec42df1aa))
- **remote**: Record git-commit provenance on push/pull ([`5eda38c`](https://github.com/jrollin/cartog/commit/5eda38c21938248db6b7e56ae5457708fe2642dc))
- **release**: Add --dry-run flag to release.sh ([`a3fe6fb`](https://github.com/jrollin/cartog/commit/a3fe6fbc686b96308a88a14a0f03795981217d0c))

### Refactor

- **remote**: Serialize push/pull JSON via serde and hex-whitelist the commit suffix ([`53f4190`](https://github.com/jrollin/cartog/commit/53f41901288f4ac0ccca5cd28ec30d7a8b342db0))

### Testing

- **indexer**: Use a fake AWS key in the ASIA redaction test ([`9710ae2`](https://github.com/jrollin/cartog/commit/9710ae2190040eb978eff7a2116b09238d6c8255))

## [0.21.1] - 2026-06-01

### Bug Fixes

- **skill**: Gate self-update on capability, not version boundary ([`3d3664a`](https://github.com/jrollin/cartog/commit/3d3664a6a1a83558a58eb6eaedb28bcb6847ac45))

### Miscellaneous

- **cliff**: Silence merge-commit parse warnings and group build/bench/skill ([`43da868`](https://github.com/jrollin/cartog/commit/43da868182b903a69eff513371eed4a8b8f15980))

## [0.21.0] - 2026-05-31

### Bug Fixes

- **lsp**: Reap child on Drop and detect binaries cross-platform ([`8ea5d3b`](https://github.com/jrollin/cartog/commit/8ea5d3b90893baf1b6bb352535539045cbedc182))
- **site**: A11y accessible names + SEO metadata ([`419a8c2`](https://github.com/jrollin/cartog/commit/419a8c23ef194532d7de09108b8331c5235ef79e))

### Features

- **site**: Migrate landing page to Astro static site ([`06c3be8`](https://github.com/jrollin/cartog/commit/06c3be8b5ec84fc04f127625b0ccbfa655484637))
- **site**: Collapsible docs sidebar + on-this-page rail ([`5abe23a`](https://github.com/jrollin/cartog/commit/5abe23a8490d1f85859932ec0e60603318755d1e))

### Refactor

- **core**: Make symbol_id take a typed SymbolKind ([`e9b1b14`](https://github.com/jrollin/cartog/commit/e9b1b147b25b0185a3276c2e386829a9a0030547))
- **languages**: Thread ParentScope instead of positional parent pair ([`a6e7e55`](https://github.com/jrollin/cartog/commit/a6e7e5560f7f8c8940ea8d32eebe29809cb743e6))
- **db**: Split the 6210-line lib.rs Database impl into store/ submodules ([`7c342f0`](https://github.com/jrollin/cartog/commit/7c342f0a9aeefa41ffb7311958eddebe1b15f5b3))
- **mcp**: Extract single-writer election into single_writer.rs ([`ca93b0d`](https://github.com/jrollin/cartog/commit/ca93b0d09a6eb5da18844b84eb59fedfd63eb16f))
- **cli**: Extract doctor command into commands/doctor.rs ([`fa49e31`](https://github.com/jrollin/cartog/commit/fa49e3108f6e3e3ece89c366cf3e28f8749994ad))
- **cli**: Extract config and savings rendering from commands/mod.rs ([`b7e99c2`](https://github.com/jrollin/cartog/commit/b7e99c2be81350ac8df0bd4c383605660fd5059a))
- **indexer**: Split merkle, git, and content into submodules ([`cbc0871`](https://github.com/jrollin/cartog/commit/cbc0871944595546ca054473a8be12de6d6efb3b))

### Testing

- Assert real behavior instead of padding coverage ([`1708dc5`](https://github.com/jrollin/cartog/commit/1708dc511b9f4713350cbb0dcb1e41bd37567526))
- Remove flake and no-op patterns from the suite ([`457bb95`](https://github.com/jrollin/cartog/commit/457bb9524caf58624c913891efcaea1b6b033456))
- Remove duplicate auth fixture under crates/cartog ([`ba69ff5`](https://github.com/jrollin/cartog/commit/ba69ff57bf962a0dfd21aaf884102c93465f4cf1))

## [0.20.0] - 2026-05-30

### Benchmarks

- Black_box, split into ONNX-aware targets, cover all 8 languages ([`55e8b1f`](https://github.com/jrollin/cartog/commit/55e8b1f65510d2f477162b31db946b4ff88e1674))

### Bug Fixes

- **db**: Preserve multi-char lowercase mappings in normalize_symbol_name ([`2bd3895`](https://github.com/jrollin/cartog/commit/2bd3895d12ce14eddffe9cb43be1a7c9500097d2))
- **indexer**: Skip files with no registered extractor instead of panicking ([`7e0fef5`](https://github.com/jrollin/cartog/commit/7e0fef5adf94daaa01ee4816f5ec13354398c8c8))
- **benchmarks**: Correct recall matching and unify the fixture filter ([`4490daf`](https://github.com/jrollin/cartog/commit/4490daf9edbcd559b26cce6ece2ed5f877afa123))
- **benchmarks**: Isolate per-fixture indexes and correct scenario 04 ([`935aeae`](https://github.com/jrollin/cartog/commit/935aeae7b4cfe2b7a85fc5fdaf91b0fb22ebf019))
- **benchmarks**: Address PR review (credentials, rag warnings, dart row) ([`8d7dc66`](https://github.com/jrollin/cartog/commit/8d7dc660c723b2ee537e9d920c96c071378a3031))
- **mcp**: Address CodeRabbit review on output schemas ([`11613c2`](https://github.com/jrollin/cartog/commit/11613c26d1b67a8371ce80585bcaa01accdf0422))
- **self-update**: Address PR #79 review ([`0680551`](https://github.com/jrollin/cartog/commit/068055126803864408071feb6485563550d4ec09))
- **self-update**: Make plugin bumps seamless for all cohorts ([`8dbc79c`](https://github.com/jrollin/cartog/commit/8dbc79ce50ba51656e9d38cf5872b173d664ef90))

### Build

- Add workspace lints and a bench profile ([`49a1fa5`](https://github.com/jrollin/cartog/commit/49a1fa52fcfed948b66e233c99176fa250b58fba))

### Documentation

- **agents**: Add Rust standard section to coding conventions ([`e095870`](https://github.com/jrollin/cartog/commit/e09587007335afb6f9a03bbc8ac8ab4222fb598f))
- **usage**: Note that unknown provider values are rejected at load ([`2ccf4be`](https://github.com/jrollin/cartog/commit/2ccf4be5b2091f6876dd1585c5fa98dbab00ba3c))
- **site**: Document MCP tool annotations and structured output ([`63a0dc4`](https://github.com/jrollin/cartog/commit/63a0dc45a747fd5c09950a341f1aa403d7e1664c))

### Features

- **config**: Reject unknown embedding/reranker provider at load time ([`470393b`](https://github.com/jrollin/cartog/commit/470393b9801e26abfbc1c4ea9233d255be2fce11))
- **mcp**: Add readOnlyHint and title annotations to all tools ([`0377202`](https://github.com/jrollin/cartog/commit/0377202f9c8c5c1f3223c4f79e45ba920a4285f8))
- **mcp**: Emit outputSchema and structuredContent for read tools ([`2fad86e`](https://github.com/jrollin/cartog/commit/2fad86ecc5084f1338538ed9334d93b6560a3f3b))
- **self-update**: Defer in-session updates to the session boundary ([`cfca42c`](https://github.com/jrollin/cartog/commit/cfca42c9eec405b2152489691b84159a60037a8c))

### Performance

- **rag**: Drop per-batch string clones in embedding flush ([`6150f53`](https://github.com/jrollin/cartog/commit/6150f53bcefad8928be3b9089e769a99755b5401))

### Refactor

- **core**: Add #[must_use] to Symbol/Edge constructors and accessors ([`7faf1ad`](https://github.com/jrollin/cartog/commit/7faf1ad2a2ad8711c398827ebdb1e582b7bad928))
- **languages**: Extract shared last_segment helper ([`724be34`](https://github.com/jrollin/cartog/commit/724be34783381d1f1d74021335b10100c7ccb4f1))
- **indexer**: Use Entry API in extract_with_cached ([`0504ce8`](https://github.com/jrollin/cartog/commit/0504ce83e955c5f40b9a07164f47d606e2573bf5))

### Testing

- **mcp**: Cover read-tool handlers over a real indexed DB ([`6e41a00`](https://github.com/jrollin/cartog/commit/6e41a007f9ea94a545c5654031732a5059aadf67))
- **cli**: Cover read-command bodies over a real indexed DB ([`d20d9b4`](https://github.com/jrollin/cartog/commit/d20d9b43b432aa635f25e10d8a39478db186f8b4))
- **rag**: Cover lazy hybrid-search factory gating ([`feed1f1`](https://github.com/jrollin/cartog/commit/feed1f16bf781bd191058ed31b545d926ba8474f))
- **watch**: Cover validate_pid_lock_config branches ([`19c89be`](https://github.com/jrollin/cartog/commit/19c89bedc79ae5a43438b916261b1fc14fbcd0bd))
- **ide**: Cover process_spec merge + write core ([`a1f0d39`](https://github.com/jrollin/cartog/commit/a1f0d3985647fddfc692b3a28453cace946cd492))
- **remote**: Cover region resolution and S3 error helpers ([`308e944`](https://github.com/jrollin/cartog/commit/308e9444bdfebc484d41b494314762df2befcf90))

## [0.19.0] - 2026-05-28

### Bug Fixes

- Address 15 review findings on adoption branch ([`6255823`](https://github.com/jrollin/cartog/commit/62558235d1be50ecdb17f6070a438223ace78cce))
- **review**: Empty-result CLI logging, savings error-match, fence langs ([`54daa60`](https://github.com/jrollin/cartog/commit/54daa60af37fa2b744a99343a5895e9916ce7867))
- **review**: Adversarial-review findings on the unpushed diff ([`faf9794`](https://github.com/jrollin/cartog/commit/faf9794d2c4a3349907d8641037a0ae83a6bfa44))
- **benchmarks**: Wire Java and PHP fixtures into the suite ([`8d71ece`](https://github.com/jrollin/cartog/commit/8d71ece18e67355932dae6b41c0ad9ed79e8175c))
- **languages**: Address Dart extractor PR review ([`50919c2`](https://github.com/jrollin/cartog/commit/50919c20a8c14c93a2bbaca151b4b3f2fdd4ba99))

### Documentation

- **adoption**: Quantified hero, agent snippet, collapsible MCP setup ([`813836a`](https://github.com/jrollin/cartog/commit/813836a25d7bae98a072bfd902e921b2d14d2df2))
- **site**: Add example output for every command in usage.html ([`056867d`](https://github.com/jrollin/cartog/commit/056867d358f0884bb1f856e1a19892a53428faa3))
- Explain Claude Code --watch asymmetry, document cartog install alias ([`8a73027`](https://github.com/jrollin/cartog/commit/8a73027974e4f989a0f7bd97f7823559ce09c3aa))
- **usage**: Surface Configuration, RAG, and Integration before CLI list ([`5cfa4ca`](https://github.com/jrollin/cartog/commit/5cfa4ca07698575a0799b6c2f1a83971baee813b))
- Remove spec files and references ([`58872bd`](https://github.com/jrollin/cartog/commit/58872bda755bbce92319a612e61e1c5d70cca0ef))

### Features

- **cli**: Add `cartog install` as visible alias of `cartog ide` ([`2a142a7`](https://github.com/jrollin/cartog/commit/2a142a7cc679cacbb0b339e6b552b53918266eff))
- **stats**: Add cartog stats --savings and cartog savings alias ([`ffc533f`](https://github.com/jrollin/cartog/commit/ffc533fd25ba39695aff804ba2027f5df16514b1))
- **cli**: --mermaid for hierarchy, deps, and map ([`1052db2`](https://github.com/jrollin/cartog/commit/1052db2f56d1ec85ce78449a48757062dc8bd0c1))
- **cli**: Cartog install takes positional clients (brew/npm convention) ([`bf7988d`](https://github.com/jrollin/cartog/commit/bf7988d5d4d959bc79ab9b8453f41046eaf37a77))
- **savings**: With/without/saved breakdown + per-tool call counts ([`0b646d2`](https://github.com/jrollin/cartog/commit/0b646d2804fe058fd26524ea4b79bb636c720b44))
- **languages**: Add Dart extractor ([`4376b30`](https://github.com/jrollin/cartog/commit/4376b305fa82ac3aaaee8f1ad4d5c19da370be86))

## [0.18.0] - 2026-05-27

### Documentation

- **crates**: Add cartog-process-lock README; sync crate READMEs with code ([`ce111e7`](https://github.com/jrollin/cartog/commit/ce111e719c7e71c06516324efab1d36d0df62f49))
- Reorganize docs/, amend convention, fix stale site/docs facts ([`e74523c`](https://github.com/jrollin/cartog/commit/e74523c18ff14bc092dd8ef02c8fcbb4a83b9fd6))
- Fix PID-file fence lang, drop duplicate watch Status, en-dash range ([`2b2cfef`](https://github.com/jrollin/cartog/commit/2b2cfef7a85e9798a0cabcaccb278ebe48a51de9))

### Features

- **build**: Include Ollama embedding provider in default features ([`5413379`](https://github.com/jrollin/cartog/commit/5413379b6e3037c7872e4650706a7ea7915fff0c))

## [0.17.2] - 2026-05-27

### Bug Fixes

- **rag**: Always emit Storing and use post-filter total for embedding progress ([`4c86815`](https://github.com/jrollin/cartog/commit/4c8681598b9a96f7b17d56da24493dfb2b393dca))
- **mcp**: Drain progress forwarder on tool error paths ([`41474b9`](https://github.com/jrollin/cartog/commit/41474b99173dc8291018dcb0015258c0862a5030))
- **mcp**: Allow(dead_code) on Phase::Custom for --no-default-features builds ([`43bb565`](https://github.com/jrollin/cartog/commit/43bb565c50b9183cbcd217b891cd6a6dfc862718))
- **progress**: Correct Storing semantics for both indexers ([`7286878`](https://github.com/jrollin/cartog/commit/7286878d21f6994913cdd89b968d0048f2471400))
- **tests**: Close ETXTBSY race in self_update_test binary copy ([`6d3757b`](https://github.com/jrollin/cartog/commit/6d3757ba31d4e820d921bda4851ea2bf3874cccc))
- **lsp**: Canonicalize root in parse_definition_response, refresh doc ([`c2daed7`](https://github.com/jrollin/cartog/commit/c2daed7d112a6dfa3f9d243e40d8071bb54f009a))
- **serve,watch**: Reject inverse half-config + cwd-anchor bare relative slots ([`39c8865`](https://github.com/jrollin/cartog/commit/39c886599859ae466d8aa709c6118fa06fa79af9))
- **cli**: Gate pid_lock_slot on default_state_dir presence ([`451b8e8`](https://github.com/jrollin/cartog/commit/451b8e832dab1b48a803a398cd68b7b378135e07))
- **lsp**: Use symmetric raw paths in parse_definition_response fallback ([`d4e7a66`](https://github.com/jrollin/cartog/commit/d4e7a66257c6ec9b2c5d0cdca5e01592fb1147a9))
- **mcp**: Harden promoter handoff against partial promotion ([`d155058`](https://github.com/jrollin/cartog/commit/d155058cb426459454de1a03992c794e36d66a25))
- **watch,db,process-lock**: Bounded Drop join, state-guarded edge marks, capped sweep ([`7510634`](https://github.com/jrollin/cartog/commit/7510634f5112927b99e1a9d9e681357d5ea2e6dd))
- **state**: Normalize CurDir in slot_for_db step-3 fallback ([`a3c54ed`](https://github.com/jrollin/cartog/commit/a3c54edc99f461183181c16dd2495f867e79f2b5))
- **lsp,process-lock**: Address PR review comments ([`7b59e4e`](https://github.com/jrollin/cartog/commit/7b59e4e7e64cb87b0f20d5b9a605c1d469228c9e))
- **deps**: Bump rust-s3 0.35 → 0.37 to clear RUSTSEC vulns ([`9ad590f`](https://github.com/jrollin/cartog/commit/9ad590f87eb9065719059608e6deb4e96ef9a754))
- **remote**: Surface read_config IO errors, close floci container leak, dehardcode schema version ([`d7b8805`](https://github.com/jrollin/cartog/commit/d7b8805686e47bc973f59f352652e6a97efc65b4))
- **test**: Stop flaky sha256 mismatch in pull_refuses_non_cartog_sqlite ([`015ec6c`](https://github.com/jrollin/cartog/commit/015ec6c4296ae0ba257141d245ceec67abcc9343))
- **remote**: Distinguish malformed schema-version header, add EXDEV install fallback ([`ca5ba2d`](https://github.com/jrollin/cartog/commit/ca5ba2dbe1aed04d79f6e90aac36536c37662898))
- **self**: Scope migrate-db peer check to the target database ([`d84b3b9`](https://github.com/jrollin/cartog/commit/d84b3b900b30baab88f4825aae90acc671359c85))
- **rag**: Actionable errors when Ollama is unreachable or model is missing ([`99d7283`](https://github.com/jrollin/cartog/commit/99d72833f38cd581037ec5d44f3839331736529d))
- **cli**: Actionable errors for corrupt or read-only database ([`3bc5800`](https://github.com/jrollin/cartog/commit/3bc58002bff3c341325d7488881605b04ba9db3f))

### Documentation

- Document MCP progress notifications for index tools ([`5113a74`](https://github.com/jrollin/cartog/commit/5113a742a90e6ffab2f08edcb32b41b037a6f699))
- **site,usage**: Expand progress-notification description and add to site ([`a13f39f`](https://github.com/jrollin/cartog/commit/a13f39f89207564a3cb204496639cb61f892820f))
- Trim verbosity and split MCP per-client setup out of usage.md ([`dbc2fe0`](https://github.com/jrollin/cartog/commit/dbc2fe053d154cfd3a7374debcaa8ed3a5985d16))
- Sync with UX changes and fix stale command/tool counts ([`1f68cd1`](https://github.com/jrollin/cartog/commit/1f68cd119cd16d4d770483d5b253a2537ca6367c))
- **site**: Sync usage.html with UX changes; fix ensure_indexed.sh path ([`26ac1a9`](https://github.com/jrollin/cartog/commit/26ac1a996ff7438335824aec6ab062d1b428cab6))

### Features

- **indexer**: Add optional progress callback to index_directory ([`6c43a23`](https://github.com/jrollin/cartog/commit/6c43a233133093abf6de89b90f19c02ee8b64bec))
- **rag**: Add optional progress callback to index_embeddings ([`480e8b8`](https://github.com/jrollin/cartog/commit/480e8b82b9f6730b8b0e8dc4cddf674a611d1e0c))
- **mcp**: Emit notifications/progress for cartog_index and cartog_rag_index ([`efe82c4`](https://github.com/jrollin/cartog/commit/efe82c4512ff02d5c829777152a021204f1dd99b))
- **mcp**: Honor notifications/cancelled in cartog_index and cartog_rag_index ([`22ab398`](https://github.com/jrollin/cartog/commit/22ab398078566e96deabd38ffe6ffcdb8f9e12d0))
- **db**: Split resolution_state=3 for edges with external targets ([`f1286e3`](https://github.com/jrollin/cartog/commit/f1286e3dc22bbcb91366c2689b98fcd745e896a6))
- **serve,watch**: DB-scoped PID lock slots + stale-file sweep ([`d382de9`](https://github.com/jrollin/cartog/commit/d382de98a16a66fad6e36f6c40651e8f7528d2bc))
- **remote**: Add opt-in S3 index sync via `cartog push` / `cartog pull` ([`22ee0a5`](https://github.com/jrollin/cartog/commit/22ee0a594729820bf52222b4361c617b68078891))
- **cli**: Improve index UX — progress, clear messaging, actionable errors ([`404075f`](https://github.com/jrollin/cartog/commit/404075feedaad3bb35d2bdc49b3e32977aeb5267))
- **cli,mcp**: Suggest near-miss symbol names on empty navigation results ([`d14e67b`](https://github.com/jrollin/cartog/commit/d14e67bd644da3cb07d8862c098486e130191bac))
- **indexer**: Report files skipped for unsupported languages ([`455bfd3`](https://github.com/jrollin/cartog/commit/455bfd370448cd210a112279b86d931b358b1a5f))
- **cli**: Hint to run index when stats shows an empty database ([`a253478`](https://github.com/jrollin/cartog/commit/a2534786232d2afa51bcf897d899a2b3e73d0bd6))

### Miscellaneous

- **tests**: Tighten PR #55 review follow-ups ([`769eab2`](https://github.com/jrollin/cartog/commit/769eab2a4c5ff1af049732720776d27328d9326f))
- **tests**: Address /code-review findings on PR #55 follow-ups ([`6111b8f`](https://github.com/jrollin/cartog/commit/6111b8f99dcb1b0996bf27df158a0d14cee4d21f))
- **plugin**: Non-blocking onboarding with /cartog-install repair verb ([`f498e80`](https://github.com/jrollin/cartog/commit/f498e80f6e662343a518e0d512b58da1a443e07f))
- **plugin**: Address remaining /code-review findings (#8, #12, #13, #14) ([`eab61ef`](https://github.com/jrollin/cartog/commit/eab61efd5765d1c52a81d95a385c1ca294e701ae))

### Testing

- **remote**: Close deferred gaps from round-3 review ([`5e17ce9`](https://github.com/jrollin/cartog/commit/5e17ce9e52c0877c6335375cc8e4d539ca1ac562))
- **skill**: Match optional CARTOG_PROGRESS=1 prefix in DB-path patch ([`629d420`](https://github.com/jrollin/cartog/commit/629d42067e5a706ae010d341a37cca4465562ac1))

## [0.17.1] - 2026-05-20

### Bug Fixes

- **db**: Retry embedding-dimension migration on SQLITE_BUSY ([`a75dec0`](https://github.com/jrollin/cartog/commit/a75dec038215d71ec3463c8ae4f8673f3abc8b2c))
- **rag**: Detect provider/model swap, not just dimension change ([`c1a4112`](https://github.com/jrollin/cartog/commit/c1a411201e85a65a1ab60f8c4a902bc8d8e8c34e))
- **serve,rag**: Close race windows and stabilize embedding fingerprint ([`949ac43`](https://github.com/jrollin/cartog/commit/949ac43ddacd87676157ea0f70e8b3bab866907a))
- **db**: Wrap migration writes in transactions + tighten schema-drift error ([`1a563f7`](https://github.com/jrollin/cartog/commit/1a563f79331bedacb1196df9fbdfc9899a3c71f5))
- **rag**: Drop fingerprint reconcile from cartog rag search ([`f66b796`](https://github.com/jrollin/cartog/commit/f66b796a5d080572f5e4186c882b78ee8c0d35af))
- **mcp**: Harden promotion ordering, retry, validation, and cancellation ([`9e59f5b`](https://github.com/jrollin/cartog/commit/9e59f5baa5bdbc2bd2dda505e21cf49721b52884))
- Address inline review findings on PR #55 fixes ([`081cdfc`](https://github.com/jrollin/cartog/commit/081cdfc20b816c45e932cb7766e754627966bcc4))
- **mcp**: Poison-safe promotion + surface watcher_active in cartog_stats ([`9f157fe`](https://github.com/jrollin/cartog/commit/9f157fe87dba19f55262c2c7fac98de3bacbefc2))

### Documentation

- Spec + sync for single-writer MCP ([`bc2a747`](https://github.com/jrollin/cartog/commit/bc2a7470a460d8b1456700f54f91de1e9c1b2b86))
- Drop unsafe manual lock deletion + fix log copy + state_dir path ([`4d876b1`](https://github.com/jrollin/cartog/commit/4d876b1eda51765da28b49821745036acb4532b1))
- **spec**: Record review fixes + correct cartog rag search reconcile claim ([`8c01bde`](https://github.com/jrollin/cartog/commit/8c01bded3a33369b15925eda58a8f75d23ffea43))

### Features

- **serve**: SIGTERM-aware shutdown, PID-reuse-safe locks, quieter MCP logs ([`2904177`](https://github.com/jrollin/cartog/commit/29041775b9def2ba83df38c9a7a63455171d6e55))
- **serve**: Single-writer election via O_EXCL PID locks ([`c882021`](https://github.com/jrollin/cartog/commit/c88202170a75c50f8421a28a5c2761baac0ad24e))
- **db**: Database::open_readonly for secondary cartog processes ([`56d220c`](https://github.com/jrollin/cartog/commit/56d220cc5262df5b82c0c8fb019e93b1da373bf4))
- **mcp**: Attach read-only when another cartog process is primary ([`82c6f24`](https://github.com/jrollin/cartog/commit/82c6f24b2292313a1c94ca81a3c885f887df57cc))
- **db,watch**: Open_existing_rw + watcher skip flags for promotion ([`5d8fe84`](https://github.com/jrollin/cartog/commit/5d8fe84545cbad8afb323fd1534b95a7018c93f4))
- **mcp**: Promote secondary to primary when watched holder dies ([`24c5c70`](https://github.com/jrollin/cartog/commit/24c5c70b54976ea791facfcfa5eaa9e31b309aff))

## [0.17.0] - 2026-05-19

### Bug Fixes

- **indexer**: Skip LSP edge resolution on no-op reindex ([`1d445bf`](https://github.com/jrollin/cartog/commit/1d445bf29eaae3e5135e84a38160e3c643ec07a5))
- **db**: Keep target_id and resolution_state in sync across all UPDATE sites ([`264033b`](https://github.com/jrollin/cartog/commit/264033b8e72cc46322718910348d72f8ef29e2b1))

### Documentation

- **lsp**: Clarify two-mode coverage in no-servers regression test ([`a0533f6`](https://github.com/jrollin/cartog/commit/a0533f64f87a3b55d12b9ec1c660c20f88c8f840))

### Features

- **db**: Persist edge resolution_state, skip unresolvable in LSP pass ([`ccbbea3`](https://github.com/jrollin/cartog/commit/ccbbea34b6cb93ac8bb8b5c9e701e4dcbf7f08a9))

## [0.16.2] - 2026-05-19

## [0.16.1] - 2026-05-19

## [0.16.0] - 2026-05-19

### Bug Fixes

- **docs**: Correct factual counts to match the codebase ([`f6936d8`](https://github.com/jrollin/cartog/commit/f6936d8836d26f673e05e0f0b66cf2303e66e69f))
- **site**: Correctness gaps in editor row, scope filter wording, and stats footnoting ([`1ddecad`](https://github.com/jrollin/cartog/commit/1ddecaddc17fb1586e9d50e5fe145d5a0311305c))
- **skill**: Document init, ide, map, and the changes->impact workflow ([`19bdd3a`](https://github.com/jrollin/cartog/commit/19bdd3afe2e7c0b6c2f14d92944cf4371479ce26))
- **skill**: Correctness pass + stress tests for ensure_indexed.sh ([`4f39fd5`](https://github.com/jrollin/cartog/commit/4f39fd5656157af3048138dae64e674d3e36f71f))
- Address CodeRabbit review findings ([`2f8c54c`](https://github.com/jrollin/cartog/commit/2f8c54cd90ae02558a8ca0cc87047f4aeb6cce1b))

### Documentation

- Sync README + usage to two-step bootstrap flow ([`bb12d61`](https://github.com/jrollin/cartog/commit/bb12d61ecef46cf54fd3dfc023730e2ef04ecc66))

### Features

- **cli**: Add init and ide for one-step MCP setup ([`c2ff8cd`](https://github.com/jrollin/cartog/commit/c2ff8cd1919be68bb14308451f72fa2cc9373f04))
- **site**: Install script + landing polish for non-Rust onboarding ([`eb13235`](https://github.com/jrollin/cartog/commit/eb1323538e118666014838775a1c6cc3a394d4ec))
- **ide**: Interactive picker with dialoguer ([`d21e9e6`](https://github.com/jrollin/cartog/commit/d21e9e6bed5dd2e3620788c3440e2f68f3c0168f))
- **site**: Landing redesign, brand SVGs, fresh demo ([`e3b79ab`](https://github.com/jrollin/cartog/commit/e3b79abc26f9238d8cd046a7e93eca94915f162a))
- **skill**: Ensure_indexed.sh hints at cartog init on fresh repos ([`7f81194`](https://github.com/jrollin/cartog/commit/7f811947d4b5a1e0e1b08f2e5b54a780ddd1de29))
- **skill**: Defer index when .cartog.toml is missing on TTY sessions ([`4702206`](https://github.com/jrollin/cartog/commit/470220602123f5a7d558870b968deea7f7d5620f))

### Miscellaneous

- De-pin versions, add Code of Conduct + site hygiene ([`603f401`](https://github.com/jrollin/cartog/commit/603f401e1459a9e8f5815908adb458e40e7a5503))

### Refactor

- **cli**: Cartog init is now config-only ([`3a1c15d`](https://github.com/jrollin/cartog/commit/3a1c15d4fea6ae774e297fabc4f22a2e18fb7e2a))
- **docs**: Hoist bootstrap, fix language count rule, add decision matrix ([`169a91f`](https://github.com/jrollin/cartog/commit/169a91f104004cddbd1f29054425f619ce5bbb04))

## [0.15.1] - 2026-05-17

### Bug Fixes

- **db**: Add PRAGMA busy_timeout to prevent SQLITE_BUSY under concurrency ([`aeed052`](https://github.com/jrollin/cartog/commit/aeed0523ffc4269f06c86ae91e03f10f35687041))

### Build

- **make**: Generalize Docker fallback to all fixture-validation targets ([`db38c9a`](https://github.com/jrollin/cartog/commit/db38c9a3f22a04d09ca5b5f97f19d306c01e415d))

### Miscellaneous

- Add CODEOWNERS file ([`3969d6b`](https://github.com/jrollin/cartog/commit/3969d6b99e90e63efa66d97c24dc43d92090d802))

## [0.15.0] - 2026-05-17

### Bug Fixes

- **self**: Harden migrate-db edge cases ([`27bb9a5`](https://github.com/jrollin/cartog/commit/27bb9a5b2d21d257c3f319863ecc170ef1b6a3d3))

### Documentation

- **readme**: Add contributors section (#39) ([`cf1008d`](https://github.com/jrollin/cartog/commit/cf1008d7cf5577d77912e2f628d78fcdeeb5ecc1))

### Features

- **db**: Move default database into .cartog/ directory ([`0130d65`](https://github.com/jrollin/cartog/commit/0130d650f40266bd472e923865051f3c271e1c64))
- **languages**: Add PHP support via tree-sitter-php ([`9468aa0`](https://github.com/jrollin/cartog/commit/9468aa0094fe017153cb02bda207aba0e539ede1))
- **lsp**: Add PHP support via Intelephense/Phpactor (#40) ([`5fe298f`](https://github.com/jrollin/cartog/commit/5fe298f7a158d5918fb81c1fa22d8fd42131b9f3))

### Miscellaneous

- PHP doc alignment + webapp_php benchmark fixture (#38) ([`d54561e`](https://github.com/jrollin/cartog/commit/d54561eec44362522624bf48e1ff366a60e4d752))

## [0.14.5] - 2026-05-07

### Bug Fixes

- **skill**: Install to ~/.local/bin when ~/.cargo/bin is not on PATH ([`62d3c1c`](https://github.com/jrollin/cartog/commit/62d3c1cd6282e875ff64a74f453ef47e5721514f))

## [0.14.4] - 2026-05-07

### Bug Fixes

- **skill**: Defer cartog self update to SessionEnd to avoid peer-running deadlock ([`2e68387`](https://github.com/jrollin/cartog/commit/2e68387d5700b0b2a8a043a41a1af72e25996b43))

## [0.14.3] - 2026-05-07

### Performance

- **skill**: Move heavy session-start work to background pipeline ([`490a1b3`](https://github.com/jrollin/cartog/commit/490a1b3ec1c95cb7638a8c3946bfeffd5988b478))

## [0.14.2] - 2026-05-06

### Bug Fixes

- **skill**: Auto-install/update cartog binary against plugin version ([`6c5a296`](https://github.com/jrollin/cartog/commit/6c5a296abe0c65fb971e35717644914a407e0e8a))

## [0.14.1] - 2026-05-06

### Bug Fixes

- **skill**: Print actionable install guide when cartog is missing ([`8feb09c`](https://github.com/jrollin/cartog/commit/8feb09c4a853391a1abdac4a14216a334411748d))

## [0.14.0] - 2026-05-06

### Bug Fixes

- **plugin**: Use semver compare in update check, not string equality ([`7cea701`](https://github.com/jrollin/cartog/commit/7cea70192de0dd4c664e56514d16556fdd866143))
- **self-update**: Harden upgrade flow against post-swap edge cases ([`81eac1f`](https://github.com/jrollin/cartog/commit/81eac1fa685c4ff18f3ba19e3564e3f43fab028e))
- **release**: Publish cartog-process-lock to crates.io ([`76a2ba1`](https://github.com/jrollin/cartog/commit/76a2ba1e87572290b49a74e48390cc5d20dc650b))
- **test**: Work around Linux ETXTBSY in smoke_test unit tests ([`3596c58`](https://github.com/jrollin/cartog/commit/3596c58eba0286095b9df106b59cf3a329796c73))

### Documentation

- **release**: Point publish step env back to job-level NOTE ([`63ff2c7`](https://github.com/jrollin/cartog/commit/63ff2c76f3f2e0735e3d2819d3dda8e25db2a73b))
- **self-update**: Add user guide for cartog self commands ([`1894b39`](https://github.com/jrollin/cartog/commit/1894b39b7e9d2de42f1665cebd846c9c56d2b59c))
- **self-update**: Align all docs with the new feature surface ([`5dbe968`](https://github.com/jrollin/cartog/commit/5dbe96869d1a71fe4655c31e01ae97056b4d0500))
- **site**: Add `cartog self` to landing page and CLI reference ([`2a65664`](https://github.com/jrollin/cartog/commit/2a656647064241c0d53318653893fc9873e55965))

### Features

- **self-update**: Bake install source + add state module ([`97dcdda`](https://github.com/jrollin/cartog/commit/97dcddac02950726f32f4e8a257c96309bb86d50))
- **self-update**: Add `cartog self` subcommand surface ([`e1c7c87`](https://github.com/jrollin/cartog/commit/e1c7c87da1e5e925f026037889617cc09c253766))
- **self-update**: Implement `cartog self version` ([`f3028d2`](https://github.com/jrollin/cartog/commit/f3028d24a4715f2405c359df1624cae8df736f30))
- **self-update**: Implement `cartog self update --check` ([`df6f3bb`](https://github.com/jrollin/cartog/commit/df6f3bbcc3aa215ada589e7a98ff82513aefeeec))
- **self-update**: Add PID-file lock module ([`e255c07`](https://github.com/jrollin/cartog/commit/e255c074114cfbec360d9f662879917c95f7e2c7))
- **self-update**: Wire PID files into `cartog serve` and `cartog watch` ([`dabe92c`](https://github.com/jrollin/cartog/commit/dabe92cfa591ee6c8d271e349eff3d407ef882c6))
- **self-update**: Implement `cartog self update` upgrade flow ([`710e8ef`](https://github.com/jrollin/cartog/commit/710e8ef0271f416128907d41a32a19cf3d5393d3))
- **self-update**: Implement `cartog self rollback` ([`1f43dbc`](https://github.com/jrollin/cartog/commit/1f43dbcd6c1b746ee3ea66f243d13445bc6f6064))
- **self-update**: Add `should_check` predicate for auto-check ([`4bc810c`](https://github.com/jrollin/cartog/commit/4bc810cc2b75e29d53351e7456ad1cda93c9069b))
- **self-update**: Add detached background check thread ([`b14c3b4`](https://github.com/jrollin/cartog/commit/b14c3b417898a3f806866aed18ccc40da4c16f15))
- **self-update**: Hook auto-check into post-command epilogue ([`50ec48b`](https://github.com/jrollin/cartog/commit/50ec48b6620645bdc79f983e21ecf61fd11ad39a))
- **release**: Emit SHA256SUMS and bake CARTOG_RELEASE_BUILD ([`44d2a8d`](https://github.com/jrollin/cartog/commit/44d2a8dde04f6fb119800fc718a0b04813400edc))
- **plugin**: SessionStart hook delegates version check to cartog binary ([`3917ee0`](https://github.com/jrollin/cartog/commit/3917ee00a04f03194836f7270f457ba3f8a8b43e))

### Refactor

- **self-update**: Trim narration comments across feature files ([`27f644f`](https://github.com/jrollin/cartog/commit/27f644ffdb005092f58e38bc0ff0dcefd2c1cfbc))
- **release**: Harden SHA256SUMS step and document publish env ([`5fea138`](https://github.com/jrollin/cartog/commit/5fea1383d6db380dde0e8a91952682e8ea2c0411))
- **self-update**: Apply audit medium/low fixes ([`6dfe440`](https://github.com/jrollin/cartog/commit/6dfe4407a6404321b7056e6ad8b1ecf38f139147))
- **test**: Tighten wait_for_exec_ready review fixes ([`cb8c01e`](https://github.com/jrollin/cartog/commit/cb8c01eda83858905ca1fb75b99b453b67978acd))
- **self-update**: Apply CodeRabbit findings (valid subset) ([`f33910b`](https://github.com/jrollin/cartog/commit/f33910b2df5124d2abbd170477415fed55231aec))

### Testing

- **self-update**: Pinpoint coverage for spec rules in Phase 7 ([`3b93053`](https://github.com/jrollin/cartog/commit/3b930538bac1d56e7977582e63d72f300e287af6))
- **self-update**: Unit-test pure helpers for in-process coverage ([`63d1b9d`](https://github.com/jrollin/cartog/commit/63d1b9d1cbb279846da32c763b2a8f28aa152aa1))

## [0.13.2] - 2026-04-28

### Benchmarks

- **indexer**: Add ONNX-free indexing benchmarks ([`ddbbdcf`](https://github.com/jrollin/cartog/commit/ddbbdcf8d58bf607bb9778631c6ba1e69918a8e1))

### Bug Fixes

- **db**: Wrap index_directory Phase 3 in a single transaction ([`e7d854b`](https://github.com/jrollin/cartog/commit/e7d854ba87fb9dc40a00a2411e85c88487eccaf1))
- **db**: Tighten transaction contract docs + e2e rollback test ([`7cf281d`](https://github.com/jrollin/cartog/commit/7cf281da8f0180f5748c85754cccb430759a1fad))

### Documentation

- **architecture**: Add layered incremental-indexing design doc ([`0494056`](https://github.com/jrollin/cartog/commit/0494056396b2a3997f2c42c6f4b47fb39bcf6f03))

### Miscellaneous

- **security**: Bump rustls-webpki to 0.103.13 (RUSTSEC-2026-0104) ([`c4e0f0c`](https://github.com/jrollin/cartog/commit/c4e0f0cf448068ee8ac63dfd7a770a08861c4995))

## [0.13.1] - 2026-04-21

### Bug Fixes

- **languages**: Panic on multi-byte UTF-8 in markdown extractor ([`5d731d6`](https://github.com/jrollin/cartog/commit/5d731d60cf1cbce6307b4a60111cd8eeb0571d71))

## [0.13.0] - 2026-04-17

### Documentation

- Add editor-integration page (Neovim / VS Code / Emacs / Zed) (#30) ([`86b94de`](https://github.com/jrollin/cartog/commit/86b94de71ae72a97564d7caaeca264c1c88a6ec2))
- Fix debounce default, add LSP recall caveat, add docs index ([`8a23aaa`](https://github.com/jrollin/cartog/commit/8a23aaaefa8d49c97fd376c53a385b044473f666))
- Sync post-lsp-default-sweep across README, docs, site, skill ([`e20d523`](https://github.com/jrollin/cartog/commit/e20d523f302877919d095d8ceb1d6a5a5a7ca87e))

### Features

- **cli**: Cartog manpage subcommand + release artifact (#19) ([`199f0ee`](https://github.com/jrollin/cartog/commit/199f0ee94cc8d367a440f9b1f60e1cf24cbee213))
- **rag**: User-tunable retrieval + rerank knobs via .cartog.toml (#20) ([`32beae8`](https://github.com/jrollin/cartog/commit/32beae86d603c9ae6a8f77dabd16e73a4e8bb2c7))
- **mcp**: Cap tool-response size with overflow hint (#22) ([`694d123`](https://github.com/jrollin/cartog/commit/694d1233bca097fcf42ad39fa9d6c037379458db))
- **db**: Typed DbError for the open + migration path (#23) ([`6ae11d6`](https://github.com/jrollin/cartog/commit/6ae11d67cb7085595b36911e04bbcd46ca1fb464))
- **rag,cli**: Lazy reranker loading + [rag] section in cartog config (#25) ([`1208a9f`](https://github.com/jrollin/cartog/commit/1208a9fc3b476334678e7f01586d63bc49d6734c))
- **cli**: Cartog --version prints build SHA + features (#26) ([`06986bb`](https://github.com/jrollin/cartog/commit/06986bb5f7a201a7fae085c193ce48d943ed02e6))
- **watch**: Cartog watch --json streams NDJSON events (#27) ([`9feeb02`](https://github.com/jrollin/cartog/commit/9feeb028a26de73dbf6a2084c028532c636c98d5))
- **lsp**: Enable lsp feature by default ([`ca06cd8`](https://github.com/jrollin/cartog/commit/ca06cd8e3728ab24fafb38938603bbe8635829f7))

## [0.12.2] - 2026-04-15

### Bug Fixes

- **plugin**: Remove invalid agents field from manifest ([`a5a6655`](https://github.com/jrollin/cartog/commit/a5a66557cc3f34dfad4bd6d4eb32589bd6dad7be))

## [0.12.1] - 2026-04-15

### Documentation

- Split plugin install into separate steps ([`d6279d8`](https://github.com/jrollin/cartog/commit/d6279d87f0ab4b3cf76ddeca193ad99594e92c88))
- **structure**: Add agents/ and .claude-plugin/ to project tree ([`cf4f161`](https://github.com/jrollin/cartog/commit/cf4f161b9e64d848ccfea0ac7bf7e212c2cbc6c8))

### Features

- **agent**: Add codebase-onboarding agent ([`6b4fc74`](https://github.com/jrollin/cartog/commit/6b4fc744e4b9c15c9fc5d3d0ba3ed7049df9254d))
- **agent**: Add refactoring-scout agent ([`46bdb71`](https://github.com/jrollin/cartog/commit/46bdb7141113e11b36930762f60628b61e26733a))

### Testing

- **agents**: Add behavioral eval framework with golden examples ([`05056fe`](https://github.com/jrollin/cartog/commit/05056fe27771cb7348e412963d13472a7483d429))

## [0.12.0] - 2026-04-13

### Documentation

- **readme,site**: Rewrite README for broader dev audience, fix stale site content ([`9aa8a9e`](https://github.com/jrollin/cartog/commit/9aa8a9e89b54235fcfb860df990a9c6b8769cb7a))

### Features

- **release**: Enable lsp feature and add binary smoke test ([`62c7b76`](https://github.com/jrollin/cartog/commit/62c7b76f7980368cbf4cf7a611bb0a9f40b86a64))

## [0.11.3] - 2026-04-11

### Bug Fixes

- **plugin**: Use CLAUDE_PLUGIN_ROOT for hook script path ([`0f91692`](https://github.com/jrollin/cartog/commit/0f9169222f547ad99d9c64709edb6fb7e368da02))

## [0.11.2] - 2026-04-11

### Bug Fixes

- **plugin**: Remove .mcp.json to avoid duplicate MCP server with plugin ([`1bee808`](https://github.com/jrollin/cartog/commit/1bee8087a71b2b692016b8cf19b4ae7675151cc8))

## [0.11.1] - 2026-04-11

### Bug Fixes

- **mcp**: Suppress dead_code warning on tool_router field ([`b123928`](https://github.com/jrollin/cartog/commit/b123928ac496362070d9d6af32c7cb6787200195))

## [0.11.0] - 2026-04-11

### Bug Fixes

- **doctor**: Improve robustness of health checks ([`7d3931c`](https://github.com/jrollin/cartog/commit/7d3931cb2ea5962d31081e6d6c04df492b00216e))

### Documentation

- **doctor**: Add doctor command to skill and site ([`25c4689`](https://github.com/jrollin/cartog/commit/25c46898f68b60e736036a5c94d67923a7a9957f))

### Features

- **mcp**: Improve tool discoverability and agent guidance ([`3a52040`](https://github.com/jrollin/cartog/commit/3a52040ca01fa58c2147476e1c4ce86904dabf63))
- **plugin**: Use ensure_indexed.sh as SessionStart hook ([`b1994f8`](https://github.com/jrollin/cartog/commit/b1994f8dc94e5332008189ab2f9e4ed4196ab541))
- **cli**: Add doctor command to validate environment ([`3e6f00d`](https://github.com/jrollin/cartog/commit/3e6f00d3983858c416cc0d1b60135870cb51a5d6))

### Miscellaneous

- **ci**: Add codecov.yml with 1% threshold tolerance ([`7d4af4a`](https://github.com/jrollin/cartog/commit/7d4af4a75f0682a66291c31066a07a692c27220c))

### Testing

- **doctor**: Improve coverage with report and formatting tests ([`d76ee30`](https://github.com/jrollin/cartog/commit/d76ee30c2011d96728ebb42f7e7c9b74105a956f))

## [0.10.1] - 2026-04-03

### Documentation

- Add marketplace step to plugin install instructions ([`60a32fa`](https://github.com/jrollin/cartog/commit/60a32fa5e7d9fd06bf9b1042a3309e1a91410dd3))

### Features

- **mcp**: Add mcp config in plugin ([`562a2cd`](https://github.com/jrollin/cartog/commit/562a2cdb04942c7d776ca01f528c34c78315459a))

### Refactor

- **skill**: Improve SKILL.md structure and eval judge tolerance ([`c2c687e`](https://github.com/jrollin/cartog/commit/c2c687e9656db592f2a4b30d2eedc22d253eba1c))

## [0.10.0] - 2026-04-02

### Bug Fixes

- **ci**: Upgrade GitHub Actions to Node.js 24 compatible versions ([`776bb2d`](https://github.com/jrollin/cartog/commit/776bb2d505ffd8acc592822caeadeda0d4bb23a2))
- **rag**: Prevent silent vector index wipe and cache providers ([`51aad71`](https://github.com/jrollin/cartog/commit/51aad71a7a8d470911cdd517c2a88560dbd65732))
- **db**: Preserve stored embedding dimension when caller passes default ([`9667a15`](https://github.com/jrollin/cartog/commit/9667a15326787b97f762b3d1fbbf1ba69fafaf98))
- **site**: Correct stale #compare nav anchor to #why ([`2c9576f`](https://github.com/jrollin/cartog/commit/2c9576f8ed05f31e762fbaff202fb9eacd941aaf))
- **db**: Correct column mapping in search() and refs() queries ([`8f6f7ae`](https://github.com/jrollin/cartog/commit/8f6f7ae2402950457b484f97ce7822df9356f2c6))
- **cli**: Handle --kind all in search and changes commands ([`83d3fab`](https://github.com/jrollin/cartog/commit/83d3fab4bad12347de4d131157910bcc30180368))
- **db**: Wrap multi-statement deletes in transactions ([`45aca44`](https://github.com/jrollin/cartog/commit/45aca44f725028bf33a5bb71a5c231f62b331a1a))
- **db**: Add chunking guards and reorder migration ([`8fef1b1`](https://github.com/jrollin/cartog/commit/8fef1b170f09e7e81a605696e33baad10082e157))
- **indexer**: Prevent symlink loops and fix dedup collision bug ([`e5acbc4`](https://github.com/jrollin/cartog/commit/e5acbc41e81e7d2d52c47a1e686846e20bb46c07))
- **lsp**: Detect EOF in read_headers to avoid infinite loop ([`ac0ea59`](https://github.com/jrollin/cartog/commit/ac0ea59ea3e017c8d28842c44793e6269fe1856e))

### Documentation

- Update documentation for multi-provider embeddings ([`2c09bb8`](https://github.com/jrollin/cartog/commit/2c09bb822739f6afef900105e29d79d8e50eed09))
- **site**: Reorganize landing page and add provider config docs ([`f655c98`](https://github.com/jrollin/cartog/commit/f655c983548eb06e147bc999bc7fbe7b18d6668b))
- **readme**: Broaden positioning and add doc site link ([`173c3ba`](https://github.com/jrollin/cartog/commit/173c3badd95fe6f99d7c3918d44e70954e366901))

### Features

- **rag**: Pluggable embedding providers with TOML configuration ([`d6835b7`](https://github.com/jrollin/cartog/commit/d6835b771f776bac5cc028c1de2c0bbac1cbf68d))
- Add `config` command to display current configuration ([`e419cd5`](https://github.com/jrollin/cartog/commit/e419cd505aa0601c814fcc6bc498b15346973a48))

### Refactor

- Extract default constants and avoid double config-path walk ([`aaac621`](https://github.com/jrollin/cartog/commit/aaac6211e4ae213cf87c7639bd5548324dd24ae4))
- Deduplicate Ollama constants and harden config parsing ([`425a5f5`](https://github.com/jrollin/cartog/commit/425a5f581819ee8f8af8c67b699e13dd59e878d2))
- Harden types and document constraints ([`1703fd8`](https://github.com/jrollin/cartog/commit/1703fd8af21867cd47afe58876fe61dd458eda3e))

## [0.9.4] - 2026-04-01

### Bug Fixes

- **publish**: Increase delay between crate publishes to 60s ([`a260010`](https://github.com/jrollin/cartog/commit/a260010dd069bad7b90eaf618707ef057138802a))

## [0.9.3] - 2026-04-01

### Bug Fixes

- **publish**: Enable crates.io publishing for all workspace crates ([`f453017`](https://github.com/jrollin/cartog/commit/f453017c6823cc3cc0637f58480ae1560ae8edee))

## [0.9.2] - 2026-04-01

### Bug Fixes

- **publish**: Publish all workspace crates in dependency order ([`a724b96`](https://github.com/jrollin/cartog/commit/a724b9662cf48581dbad30b1324310e7a11ce834))

## [0.9.1] - 2026-04-01

### Bug Fixes

- **publish**: Add version to workspace deps and fix release pipeline ([`4b516dd`](https://github.com/jrollin/cartog/commit/4b516dd81ae0023139bc04e65fc3e8afc6aa71a8))

## [0.9.0] - 2026-04-01

### Bug Fixes

- **site**: Restore feature-card transition, fix hover border-top override, revert unauthorized padding/radius ([`cd99119`](https://github.com/jrollin/cartog/commit/cd991197402ae8a33ff6c2eaea4d22f4736c50e1))
- **site**: Remove dead stats CSS rules, remove redundant install-options grid override ([`5f2078a`](https://github.com/jrollin/cartog/commit/5f2078a3e06ac73dcded3b3b5ed57d0c13036545))
- **workspace**: Mark library crates as publish = false, fix cargo-deny policy ([`53ae662`](https://github.com/jrollin/cartog/commit/53ae662d636eeea97676f008492fbf972c973844))
- **fixtures**: Add standalone workspace to Rust fixture ([`072bf1c`](https://github.com/jrollin/cartog/commit/072bf1c469fa725770215f4c596aa8d20a8ec66c))

### Features

- **site**: Rewrite hero — eyebrow, benefit-first h1, grouped install widget, CTA buttons ([`464f718`](https://github.com/jrollin/cartog/commit/464f71889c5474b189128790d571ce7fe6f0854f))
- **site**: Replace stats section with compact stats bar below hero ([`ecbb769`](https://github.com/jrollin/cartog/commit/ecbb769fee88e07d87fd6520b531a98ed062a148))
- **site**: Add How It Works 3-step section ([`a59835c`](https://github.com/jrollin/cartog/commit/a59835c89bfe68de6e14e3abd4b31c1af1deccbe))
- **site**: Update features heading, add npx skills to install section, bump version to v0.8.1 ([`ca7ca2c`](https://github.com/jrollin/cartog/commit/ca7ca2c4f02c2582cd07252ec3e3f53bbf92cac3))
- **site**: Add live GitHub stars fetch with silent fallback ([`6865a76`](https://github.com/jrollin/cartog/commit/6865a769741499a5bbc7e5b8923289c4f0f79914))
- **site**: Redesign landing page with visual polish and CI optimization ([`3d4d2ae`](https://github.com/jrollin/cartog/commit/3d4d2aeb3d065e35861a5bfc2287ba0c71e4dd8b))
- **rag**: Add Markdown document support with code-only default ([`7f3b234`](https://github.com/jrollin/cartog/commit/7f3b234fee72bf6fc0e9fb94de95045c64754033))

### Miscellaneous

- **github**: Add community health files ([`6c247c2`](https://github.com/jrollin/cartog/commit/6c247c282db4b2f5094580425c2fcb2032576e03))

### Refactor

- Split single crate into Cargo workspace with 9 crates ([`8184e8e`](https://github.com/jrollin/cartog/commit/8184e8eb52f04fc7b8a70e1dd3bc4b3ea72d3b63))

## [0.8.1] - 2026-03-25

### Bug Fixes

- Let llm find skill direcotry ([`1505530`](https://github.com/jrollin/cartog/commit/15055309b8c1cfd56f55edd182d6927e9d3461b3))

## [0.8.0] - 2026-03-25

### Benchmarks

- Add criterion benchmarks for incremental indexing ([`6f4e308`](https://github.com/jrollin/cartog/commit/6f4e3085558a68354ae6696684851a2726fcc979))

### Documentation

- Update documentation for incremental reindexing feature ([`2776bb1`](https://github.com/jrollin/cartog/commit/2776bb1558ac66c02695f0a1a13e6cd2dffec316))

### Features

- **config**: Configurable database path via TOML config, --db flag, and env var ([`69bcb06`](https://github.com/jrollin/cartog/commit/69bcb067293cc8dad9262c08c23ffe110d1c79a5))
- **index**: Incremental AST reindexing with stable IDs and Merkle-tree diffing ([`2a9c3fe`](https://github.com/jrollin/cartog/commit/2a9c3fe1bcfda8c9db778d8d48940046e0017ca1))

## [0.7.2] - 2026-03-24

### Bug Fixes

- **plugin**: Restore marketplace.json with distinct name ([`c477286`](https://github.com/jrollin/cartog/commit/c477286cad93682db8bd4bf6c65702693ab0fe7c))

### Miscellaneous

- **plugin**: Remove marketplace.json and add metadata to plugin.json ([`3fc95e5`](https://github.com/jrollin/cartog/commit/3fc95e50bdd816d43c8dc02281e832dbf21c78ad))

## [0.7.1] - 2026-03-24

### Documentation

- **skill**: Add CLI/MCP mode detection and usage guidance ([`2361676`](https://github.com/jrollin/cartog/commit/236167632a0dc40bd2242735496993205f2d638f))

### Features

- **site**: Add landing page and docs for GitHub Pages ([`3b4e9ef`](https://github.com/jrollin/cartog/commit/3b4e9ef75324c847f051f0e40f591ee80838eccb))

## [0.7.0] - 2026-03-23

### Documentation

- Update README, skill, and project docs for LSP feature ([`10eb869`](https://github.com/jrollin/cartog/commit/10eb86912a239fcd31590565da8920d3a0d2ed7f))

### Features

- **skill**: Add version check and version-aware install (#3) ([`0542ff0`](https://github.com/jrollin/cartog/commit/0542ff094463ceb6b9b98696af4881cc3fc0d9ad))
- **lsp**: Add LSP-based edge resolution with persistent MCP server support ([`83e7cbc`](https://github.com/jrollin/cartog/commit/83e7cbcd811f6fb89c2d6fb08d843e2bac0d777b))

## [0.6.1] - 2026-03-21

### Features

- **rag**: Skip imports from embedding, sort batches by length, bump format v3 ([`de9dce3`](https://github.com/jrollin/cartog/commit/de9dce336ace4801ab0b97dbbdb92e6910ced7a8))

### Miscellaneous

- **deps**: Upgrade tree-sitter, notify, rusqlite, rmcp to latest ([`c00701b`](https://github.com/jrollin/cartog/commit/c00701b22c1264c42e12cdd1e1f640287e6378a6))

## [0.6.0] - 2026-03-21

### Bug Fixes

- Address review findings — chunking, CTE, migration logging ([`3970e5c`](https://github.com/jrollin/cartog/commit/3970e5c69a626c17866ac6027af9c308a9ec17c3))
- Embedding chunking review — UTF-8 safety, false positive filters, docs ([`0907fee`](https://github.com/jrollin/cartog/commit/0907fee98854aab82f0e6d8b166eb1faa42abe1a))

### Features

- Improve AST navigation with query API, richer types, and better edge resolution (#2) ([`e0d8039`](https://github.com/jrollin/cartog/commit/e0d80390a5d08441a563395d9afe54f9c420cb43))
- Add Claude plugin manifest ([`714c29b`](https://github.com/jrollin/cartog/commit/714c29bc5d92d74e9f50e5bcd1d94364b3bb3eab))
- Batch symbol lookup, Rust visibility precision, and docs updates ([`69b52d7`](https://github.com/jrollin/cartog/commit/69b52d7b7fffd00decaf3969dc3bf418fedd3800))
- Add --tokens budget flag and cartog changes command ([`0786420`](https://github.com/jrollin/cartog/commit/0786420558ebe26fd67489b10ab536d09f6fa41b))
- Add in-degree centrality ranking and cartog map command ([`be62b00`](https://github.com/jrollin/cartog/commit/be62b001d3f48910bcabd0ce16d696582e96d946))
- AST-aware embedding chunks with auto-versioned re-embed ([`e6de91d`](https://github.com/jrollin/cartog/commit/e6de91ddca50773e523b8de1e4a1feb10a064e38))

## [0.5.6] - 2026-03-13

### Bug Fixes

- Do exceed limit description ([`ecd612d`](https://github.com/jrollin/cartog/commit/ecd612d55a44a7587350ea1c2a0a9147196b7d2d))

## [0.5.5] - 2026-03-12

### Features

- Add information about model download on first time ([`3697cb1`](https://github.com/jrollin/cartog/commit/3697cb194db583151e205c13ac0ac85d7f0d75ee))

## [0.5.4] - 2026-03-10

### Bug Fixes

- Fix(skill): harden install and setup scripts for fresh installs
- install.sh: check curl/tar before binary download, validate Rust >= 1.70
  before cargo fallback, verify binary runs after install (detect wrong arch)
- ensure_indexed.sh: log rag setup stderr to file instead of /dev/null,
  add mkdir-based lock to prevent concurrent rag index, auto-remove stale
  locks (>1h) from crashed processes
- Remove unused query.sh (never referenced by SKILL.md)
- Add 6 new test assertions (18 total): stderr logging, lock concurrency,
  lock cleanup, stale lock recovery ([`66e1991`](https://github.com/jrollin/cartog/commit/66e1991b4620492b4d4765235f869d7295c820dc))
- Update quinn-proto 0.11.13 -> 0.11.14 (RUSTSEC-2026-0037 DoS) ([`68b0399`](https://github.com/jrollin/cartog/commit/68b039901aa99f04e212341610c573e6d3fe7973))

## [0.5.3] - 2026-03-06

### Bug Fixes

- **skill**: Add "show me" trigger patterns to cartog skill description ([`fe7020f`](https://github.com/jrollin/cartog/commit/fe7020f18285d3f5902f5b79d73d37e263967e67))

## [0.5.2] - 2026-03-06

### Documentation

- Consolidate documentation and add conventions ([`2afcb0a`](https://github.com/jrollin/cartog/commit/2afcb0aa9b42313b87138124ec3d3b570fa17cb8))
- Rewrite tech.md with comprehensive design decisions and rationale ([`71d5a90`](https://github.com/jrollin/cartog/commit/71d5a9080094d4724c742d5d7e3e0820ca90eacd))

## [0.5.1] - 2026-03-05

### Skill

- Improve chained command ([`7426704`](https://github.com/jrollin/cartog/commit/7426704796f9d901de927d036caa0448607308f8))

## [0.5.0] - 2026-03-03

### Features

- Add java lang support ([`c0c3cc0`](https://github.com/jrollin/cartog/commit/c0c3cc08141bb48a67237f891621594633d482bc))

## [0.4.5] - 2026-03-01

### Skill

- Simplify search routing and add background RAG indexing ([`ea59ccc`](https://github.com/jrollin/cartog/commit/ea59cccb79a4c56e7dd99a78d02f3d137fe4f4f3))

## [0.4.4] - 2026-02-28

## [0.4.3] - 2026-02-28

### Build

- Use ubuntu arm os ([`93c3608`](https://github.com/jrollin/cartog/commit/93c3608b5cf73a42ceeb9074ac32640b949ce142))

## [0.4.2] - 2026-02-28

### Build

- Use pure rust tls ([`4164284`](https://github.com/jrollin/cartog/commit/416428447e00caff6a3cd4e85fcf95d92e7496ca))

## [0.4.1] - 2026-02-28

### Bug Fixes

- **ci**: Remove deprecated os and use cross binaries ([`5804ed5`](https://github.com/jrollin/cartog/commit/5804ed55a1a5137abda4b8df00ae90cb88722392))

### Features

- Add RAG semantic search, file watcher, and smart search routing ([`ad92a18`](https://github.com/jrollin/cartog/commit/ad92a18ac4685813d0a1424dbbf4dddb983850f6))

## [0.3.7] - 2026-02-27

### Bug Fixes

- **extract**: Capture calls in package-level var/const initializers ([`3735bd6`](https://github.com/jrollin/cartog/commit/3735bd6e38cfd439ff8cfc0d114f98a672679043))
- **search**: Rank definitions above variables/imports in search results ([`bdfa966`](https://github.com/jrollin/cartog/commit/bdfa966ac8e7fe51d5fd029ec69860bed280622e))
- **ci**: Resolve gitleaks false positive on fixture fake API key ([`9ef398d`](https://github.com/jrollin/cartog/commit/9ef398dec824bfed4ead338d79ef53a9a99ca6d3))

### Documentation

- Rewrite README to lead with benchmarks and add demo GIF ([`01ea332`](https://github.com/jrollin/cartog/commit/01ea332aef13d8211ce55129b84f592689b82fec))

### Features

- Feat(bench): expand benchmark suite to 5 languages, 12 scenarios, and criterion benchmarks
- Add TypeScript and Go fixture codebases (48 and 45 files)
- Expand Python, Rust, Ruby fixtures to ~2.3-4K LOC each (278 files, 15.3K LOC total)
- Add 4 new scenarios: ambiguous symbol, high-fanout refs, deep call chain, deep impact
- Update scenarios 01-08 with per-language symbol names and TS/Go support
- Add Rust criterion benchmarks (17 benchmarks across 8 query types)
- Create src/lib.rs to expose modules for criterion bench access
- Add Makefile with integrity check targets (check, check-rust, check-fixtures)
- Add fixture READMEs and generator scripts for reproducibility
- Fix SIGPIPE bug in benchmark compare helpers (grep -q -> grep -c)
- Fix Go ValidationError missing Error() method for error interface ([`0ec0907`](https://github.com/jrollin/cartog/commit/0ec090745a0fffbb6fa22a68b52bd0fde8db57ff))

## [0.3.6] - 2026-02-26

### Bug Fixes

- Format error ([`515cd67`](https://github.com/jrollin/cartog/commit/515cd67f687b90c150d5c7ce451d7310f3ac4111))

## [0.3.5] - 2026-02-26

### Features

- **perf**: Optimize treesitter parser and sql ([`4746d07`](https://github.com/jrollin/cartog/commit/4746d07e35be8a0e5c8dfbce25a4948c80348b9f))

## [0.3.4] - 2026-02-26

### Miscellaneous

- **ci**: Add security checks ([`3815ee6`](https://github.com/jrollin/cartog/commit/3815ee63a0198674bf2cdb52074766fd03f7624e))
- **ci**: Update cargo deny config ([`39bd314`](https://github.com/jrollin/cartog/commit/39bd3145068d7108759edad8226f8d426c7a3c4b))

## [0.3.3] - 2026-02-26

### Documentation

- **skill**: Document cartog search command and progressive narrowing workflow ([`693f47e`](https://github.com/jrollin/cartog/commit/693f47ed25fdabdf5c3f024e3ff7659d29136020))

## [0.3.2] - 2026-02-26

### Bug Fixes

- Remove redundant clippy-flagged test assertion and enforce fmt/clippy in AGENTS.md ([`203825b`](https://github.com/jrollin/cartog/commit/203825bd6e1fe4ec3816231d92477c3eab56e5d9))

### Miscellaneous

- Add git-cliff changelog generation ([`15c45ac`](https://github.com/jrollin/cartog/commit/15c45ac49ce453167777491d29eb4b08dac140d7))
- Add changelog link to Cargo.toml ([`ca0a9dc`](https://github.com/jrollin/cartog/commit/ca0a9dc70d4450800040baf3a2caaebb377a4b32))
- Remove invalid changelog key from Cargo.toml ([`265fedf`](https://github.com/jrollin/cartog/commit/265fedf88efbe96ef7b8d983fa1b448dc10ba588))

## [0.3.1] - 2026-02-26

### Features

- Add symbol search command and MCP tool ([`7074957`](https://github.com/jrollin/cartog/commit/70749578c50d84ea44e9c8562ddae252b538b84d))

## [0.3.0] - 2026-02-26

### Features

- Add MCP server mode (`cartog serve`) ([`e94f71d`](https://github.com/jrollin/cartog/commit/e94f71da77c2612660f359abd17022d2b7e6cf39))

## [0.2.0] - 2026-02-26

### Bug Fixes

- **skill**: Improve trigger relevancy and add refactoring workflow ([`76cc2b1`](https://github.com/jrollin/cartog/commit/76cc2b1c1fcc032c785c65a069e645cb98434f7e))

### Documentation

- Add Ruby to supported languages in README and skill ([`56f3bf4`](https://github.com/jrollin/cartog/commit/56f3bf4cb326f3d4b1a85fb0c8e56ad259f6539d))

### Features

- Feat: add Ruby language extractor
Implements tree-sitter-ruby based extraction covering classes, modules,
methods (instance + singleton), imports (require/require_relative),
inheritance, mixins (include/extend/prepend), raise/rescue, and
namespaced constants. Includes 18 unit tests, benchmark fixture
(webapp_rb) with ground truth for all 7 scenarios, and documentation
updates. ([`ad3645e`](https://github.com/jrollin/cartog/commit/ad3645e213160881742556a3efd520336afb8760))

### Testing

- Improve coverage across core extractors and db layer ([`3e2c296`](https://github.com/jrollin/cartog/commit/3e2c2962294dc59cbc73909fa0236223c9e62801))

## [0.1.6] - 2026-02-26

### Features

- Add benchmark suite for measuring cartog token efficiency ([`ba11c54`](https://github.com/jrollin/cartog/commit/ba11c54983b40b945583ce5eb16c902c69674751))
- Add benchmark suite for measuring cartog token efficiency ([`f4a5c90`](https://github.com/jrollin/cartog/commit/f4a5c90ff462d05bc9999f4323d5e0f6b5030117))

## [0.1.5] - 2026-02-25

### Bug Fixes

- Correct documentation inaccuracies and stale references ([`48031f5`](https://github.com/jrollin/cartog/commit/48031f53d62ca2381941374ad95850dd9493a986))

### Features

- Use skill convention to add to favorite ai ide ([`f0df41a`](https://github.com/jrollin/cartog/commit/f0df41afd0eec6d84915c7686a7420eb4ec96f32))

## [0.1.4] - 2026-02-25

### Bug Fixes

- **ci**: Upload coverage to codecov ([`e180884`](https://github.com/jrollin/cartog/commit/e180884d768b734600d781089733ee67e3678b3f))
- Fix(rust): emit symbol for impl blocks to satisfy FK constraint
extract_impl created Inherits edges with a source_id pointing to a
synthetic impl block ID but never created the matching symbol. This
violated the edges.source_id FK constraint on any Rust file containing
`impl Trait for Type` blocks. ([`1bc51a2`](https://github.com/jrollin/cartog/commit/1bc51a267cdae88325b9eeb6d4ff03913d598a46))

## [0.1.3] - 2026-02-25

### Bug Fixes

- Release workflow in linux ([`ea55fba`](https://github.com/jrollin/cartog/commit/ea55fba135c6f4b4516676b52437c0d4637314af))

## [0.1.2] - 2026-02-25

### Bug Fixes

- Bump Cargo.toml version from git tag before build and publish ([`3c5707e`](https://github.com/jrollin/cartog/commit/3c5707e70eb1752515df0986a0254f2bd35d1069))
- Release script can be used in mac and linux ([`24f0a5e`](https://github.com/jrollin/cartog/commit/24f0a5eb4529d3ef3e90473b9ec7fc873560c1da))

### Features

- Add release script to bump version, tag, and push ([`6a9cd6b`](https://github.com/jrollin/cartog/commit/6a9cd6b4554aed81d71a059cdd865b16c85479f1))

## [0.1.1] - 2026-02-25

### Bug Fixes

- Wrong repository ([`ac56278`](https://github.com/jrollin/cartog/commit/ac562785f16ab207d28fd9e27388cdd5d8a1434d))

## [0.1.0] - 2026-02-25

### Bug Fixes

- **doc**: Typo in repo link ([`7da0682`](https://github.com/jrollin/cartog/commit/7da068242937635ef3eb2d8f12c98a54211f0677))

### Features

- Initial commit — code graph indexer with CI/CD ([`3163919`](https://github.com/jrollin/cartog/commit/3163919c7f5eb6e56ed1cdf247e4b8c67a3e5b1e))

