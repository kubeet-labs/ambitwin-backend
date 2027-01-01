# Changelog

## [0.6.2-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/tenancy-v0.6.1-alpha...tenancy-v0.6.2-alpha) (2027-01-01)


### Features

* **members:** list the members of a domain with their names ([#759](https://github.com/kubeet-labs/ambitwin-backend/issues/759)) ([7f94ba0](https://github.com/kubeet-labs/ambitwin-backend/commit/7f94ba030fb8758c8b18ddedd45b76c0082953fc))


### Bug Fixes

* **gateway:** cap request bodies at 64 KiB and 30 s in the Go services ([#719](https://github.com/kubeet-labs/ambitwin-backend/issues/719)) ([bdfa342](https://github.com/kubeet-labs/ambitwin-backend/commit/bdfa342036a16ae476be19d88663e7c216ab3a4c))
* never leave a domain without an administrator ([#728](https://github.com/kubeet-labs/ambitwin-backend/issues/728)) ([1f55676](https://github.com/kubeet-labs/ambitwin-backend/commit/1f5567633643f823a3402a6fe65f653ffd2d937c))
* **notification:** push alerts only to current domain members ([#687](https://github.com/kubeet-labs/ambitwin-backend/issues/687)) ([0a4bd63](https://github.com/kubeet-labs/ambitwin-backend/commit/0a4bd636d587dc48ed4c06f62dbbd603d4221ec6))
* start the stack and register users on a clean clone ([#672](https://github.com/kubeet-labs/ambitwin-backend/issues/672)) ([daa34ea](https://github.com/kubeet-labs/ambitwin-backend/commit/daa34ea113cfad7beb3afdb5fe3e32cedab29ab1))
* **tenancy:** answer 400 to an unknown join policy ([#749](https://github.com/kubeet-labs/ambitwin-backend/issues/749)) ([0e5c892](https://github.com/kubeet-labs/ambitwin-backend/commit/0e5c8921f4cc0e405aeea72504c2b366608bf76e))
* **tenancy:** index memberships by domain ([#750](https://github.com/kubeet-labs/ambitwin-backend/issues/750)) ([4a172b1](https://github.com/kubeet-labs/ambitwin-backend/commit/4a172b1a8b3d8a342f4e367e7deee653039e76db))
* **tenancy:** let only its own people into a company-login domain ([#715](https://github.com/kubeet-labs/ambitwin-backend/issues/715)) ([90964f5](https://github.com/kubeet-labs/ambitwin-backend/commit/90964f527c58b14bd49ca326cc1dd01fc84212d2))
* **tenancy:** list subdomains only to members of the parent ([#720](https://github.com/kubeet-labs/ambitwin-backend/issues/720)) ([51aadd7](https://github.com/kubeet-labs/ambitwin-backend/commit/51aadd761832a2f3e8d067eb5fb5fea8f79d5e88))
* **tenancy:** read manager roles from the database ([#709](https://github.com/kubeet-labs/ambitwin-backend/issues/709)) ([e9259f3](https://github.com/kubeet-labs/ambitwin-backend/commit/e9259f3fa86a863980cc89b869a1bca6c25b2a87))

## [0.6.1-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/tenancy-v0.6.0-alpha...tenancy-v0.6.1-alpha) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update auth-middleware ([#621](https://github.com/kubeet-labs/ambitwin-backend/issues/621)) ([c80b527](https://github.com/kubeet-labs/ambitwin-backend/commit/c80b5270c62fa57a6a9a7dd3d253edada90ff577))
* **deps:** update module github.com/cedar-policy/cedar-go to v1.9.4 ([#623](https://github.com/kubeet-labs/ambitwin-backend/issues/623)) ([ff22baf](https://github.com/kubeet-labs/ambitwin-backend/commit/ff22baf8e3bc89675df1bf634c22e6af540c536d))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/go-chi/chi/v5 to v5.5.0 ([#625](https://github.com/kubeet-labs/ambitwin-backend/issues/625)) ([781a997](https://github.com/kubeet-labs/ambitwin-backend/commit/781a99718e486ef282e58f78847dfa6bf16dd9a9))
* **deps:** update module github.com/golang-migrate/migrate/v4 to v4.20.1 ([#627](https://github.com/kubeet-labs/ambitwin-backend/issues/627)) ([138aa3f](https://github.com/kubeet-labs/ambitwin-backend/commit/138aa3fc744c0c03de5439720799c33e0f1bd58a))
* **deps:** update module github.com/jackc/pgx/v5 to v5.13.0 ([#646](https://github.com/kubeet-labs/ambitwin-backend/issues/646)) ([4ad61d2](https://github.com/kubeet-labs/ambitwin-backend/commit/4ad61d2ee43b321c45fd895b214cf42602813991))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#524](https://github.com/kubeet-labs/ambitwin-backend/issues/524)) ([a65dc54](https://github.com/kubeet-labs/ambitwin-backend/commit/a65dc54d499edf3e9d8a8ad4c3b40b8d24b6f3f2))
* **deps:** update module github.com/testcontainers/testcontainers-go/modules/postgres to v0.45.0 ([#648](https://github.com/kubeet-labs/ambitwin-backend/issues/648)) ([f3e84a3](https://github.com/kubeet-labs/ambitwin-backend/commit/f3e84a3cfa4d00a8ca62496b9409101d0f026ee0))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* tenancy outranked members ([#488](https://github.com/kubeet-labs/ambitwin-backend/issues/488)) ([114e036](https://github.com/kubeet-labs/ambitwin-backend/commit/114e036ad952925472e8d764679a2c3fc9c790b2))
* **tenancy:** drop the unused account.deleted reaper ([#484](https://github.com/kubeet-labs/ambitwin-backend/issues/484)) ([7463496](https://github.com/kubeet-labs/ambitwin-backend/commit/746349684e1d1ad80b089d20efe083f8bd467b62))

## [0.6.0](https://github.com/kubeet-labs/ambitwin-backend/compare/tenancy-v0.5.0...tenancy-v0.6.0) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update auth-middleware ([#621](https://github.com/kubeet-labs/ambitwin-backend/issues/621)) ([c80b527](https://github.com/kubeet-labs/ambitwin-backend/commit/c80b5270c62fa57a6a9a7dd3d253edada90ff577))
* **deps:** update module github.com/cedar-policy/cedar-go to v1.9.4 ([#623](https://github.com/kubeet-labs/ambitwin-backend/issues/623)) ([ff22baf](https://github.com/kubeet-labs/ambitwin-backend/commit/ff22baf8e3bc89675df1bf634c22e6af540c536d))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/go-chi/chi/v5 to v5.5.0 ([#625](https://github.com/kubeet-labs/ambitwin-backend/issues/625)) ([781a997](https://github.com/kubeet-labs/ambitwin-backend/commit/781a99718e486ef282e58f78847dfa6bf16dd9a9))
* **deps:** update module github.com/golang-migrate/migrate/v4 to v4.20.1 ([#627](https://github.com/kubeet-labs/ambitwin-backend/issues/627)) ([138aa3f](https://github.com/kubeet-labs/ambitwin-backend/commit/138aa3fc744c0c03de5439720799c33e0f1bd58a))
* **deps:** update module github.com/jackc/pgx/v5 to v5.13.0 ([#646](https://github.com/kubeet-labs/ambitwin-backend/issues/646)) ([4ad61d2](https://github.com/kubeet-labs/ambitwin-backend/commit/4ad61d2ee43b321c45fd895b214cf42602813991))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#524](https://github.com/kubeet-labs/ambitwin-backend/issues/524)) ([a65dc54](https://github.com/kubeet-labs/ambitwin-backend/commit/a65dc54d499edf3e9d8a8ad4c3b40b8d24b6f3f2))
* **deps:** update module github.com/testcontainers/testcontainers-go/modules/postgres to v0.45.0 ([#648](https://github.com/kubeet-labs/ambitwin-backend/issues/648)) ([f3e84a3](https://github.com/kubeet-labs/ambitwin-backend/commit/f3e84a3cfa4d00a8ca62496b9409101d0f026ee0))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* tenancy outranked members ([#488](https://github.com/kubeet-labs/ambitwin-backend/issues/488)) ([114e036](https://github.com/kubeet-labs/ambitwin-backend/commit/114e036ad952925472e8d764679a2c3fc9c790b2))
* **tenancy:** drop the unused account.deleted reaper ([#484](https://github.com/kubeet-labs/ambitwin-backend/issues/484)) ([7463496](https://github.com/kubeet-labs/ambitwin-backend/commit/746349684e1d1ad80b089d20efe083f8bd467b62))

## [0.5.0](https://github.com/kubeet-labs/ambitwin-backend/compare/tenancy-v0.4.0...tenancy-v0.5.0) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update auth-middleware ([#621](https://github.com/kubeet-labs/ambitwin-backend/issues/621)) ([c80b527](https://github.com/kubeet-labs/ambitwin-backend/commit/c80b5270c62fa57a6a9a7dd3d253edada90ff577))
* **deps:** update module github.com/cedar-policy/cedar-go to v1.9.4 ([#623](https://github.com/kubeet-labs/ambitwin-backend/issues/623)) ([ff22baf](https://github.com/kubeet-labs/ambitwin-backend/commit/ff22baf8e3bc89675df1bf634c22e6af540c536d))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/go-chi/chi/v5 to v5.5.0 ([#625](https://github.com/kubeet-labs/ambitwin-backend/issues/625)) ([781a997](https://github.com/kubeet-labs/ambitwin-backend/commit/781a99718e486ef282e58f78847dfa6bf16dd9a9))
* **deps:** update module github.com/golang-migrate/migrate/v4 to v4.20.1 ([#627](https://github.com/kubeet-labs/ambitwin-backend/issues/627)) ([138aa3f](https://github.com/kubeet-labs/ambitwin-backend/commit/138aa3fc744c0c03de5439720799c33e0f1bd58a))
* **deps:** update module github.com/jackc/pgx/v5 to v5.13.0 ([#646](https://github.com/kubeet-labs/ambitwin-backend/issues/646)) ([4ad61d2](https://github.com/kubeet-labs/ambitwin-backend/commit/4ad61d2ee43b321c45fd895b214cf42602813991))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#524](https://github.com/kubeet-labs/ambitwin-backend/issues/524)) ([a65dc54](https://github.com/kubeet-labs/ambitwin-backend/commit/a65dc54d499edf3e9d8a8ad4c3b40b8d24b6f3f2))
* **deps:** update module github.com/testcontainers/testcontainers-go/modules/postgres to v0.45.0 ([#648](https://github.com/kubeet-labs/ambitwin-backend/issues/648)) ([f3e84a3](https://github.com/kubeet-labs/ambitwin-backend/commit/f3e84a3cfa4d00a8ca62496b9409101d0f026ee0))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* tenancy outranked members ([#488](https://github.com/kubeet-labs/ambitwin-backend/issues/488)) ([114e036](https://github.com/kubeet-labs/ambitwin-backend/commit/114e036ad952925472e8d764679a2c3fc9c790b2))
* **tenancy:** drop the unused account.deleted reaper ([#484](https://github.com/kubeet-labs/ambitwin-backend/issues/484)) ([7463496](https://github.com/kubeet-labs/ambitwin-backend/commit/746349684e1d1ad80b089d20efe083f8bd467b62))

## [0.4.0](https://github.com/kubeet-labs/ambitwin-backend/compare/tenancy-v0.3.0...tenancy-v0.4.0) (2026-12-20)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#524](https://github.com/kubeet-labs/ambitwin-backend/issues/524)) ([a65dc54](https://github.com/kubeet-labs/ambitwin-backend/commit/a65dc54d499edf3e9d8a8ad4c3b40b8d24b6f3f2))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* tenancy outranked members ([#488](https://github.com/kubeet-labs/ambitwin-backend/issues/488)) ([114e036](https://github.com/kubeet-labs/ambitwin-backend/commit/114e036ad952925472e8d764679a2c3fc9c790b2))
* **tenancy:** drop the unused account.deleted reaper ([#484](https://github.com/kubeet-labs/ambitwin-backend/issues/484)) ([7463496](https://github.com/kubeet-labs/ambitwin-backend/commit/746349684e1d1ad80b089d20efe083f8bd467b62))

## [0.3.0](https://github.com/kubeet-labs/ambitwin-backend/compare/tenancy-v0.2.0...tenancy-v0.3.0) (2026-12-20)


### Features

* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#524](https://github.com/kubeet-labs/ambitwin-backend/issues/524)) ([a65dc54](https://github.com/kubeet-labs/ambitwin-backend/commit/a65dc54d499edf3e9d8a8ad4c3b40b8d24b6f3f2))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* tenancy outranked members ([#488](https://github.com/kubeet-labs/ambitwin-backend/issues/488)) ([114e036](https://github.com/kubeet-labs/ambitwin-backend/commit/114e036ad952925472e8d764679a2c3fc9c790b2))
* **tenancy:** drop the unused account.deleted reaper ([#484](https://github.com/kubeet-labs/ambitwin-backend/issues/484)) ([7463496](https://github.com/kubeet-labs/ambitwin-backend/commit/746349684e1d1ad80b089d20efe083f8bd467b62))

## [0.2.0](https://github.com/kubeet-labs/ambitwin-backend/compare/tenancy-v0.1.0...tenancy-v0.2.0) (2026-12-19)


### Features

* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#524](https://github.com/kubeet-labs/ambitwin-backend/issues/524)) ([a65dc54](https://github.com/kubeet-labs/ambitwin-backend/commit/a65dc54d499edf3e9d8a8ad4c3b40b8d24b6f3f2))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* tenancy outranked members ([#488](https://github.com/kubeet-labs/ambitwin-backend/issues/488)) ([114e036](https://github.com/kubeet-labs/ambitwin-backend/commit/114e036ad952925472e8d764679a2c3fc9c790b2))
* **tenancy:** drop the unused account.deleted reaper ([#484](https://github.com/kubeet-labs/ambitwin-backend/issues/484)) ([7463496](https://github.com/kubeet-labs/ambitwin-backend/commit/746349684e1d1ad80b089d20efe083f8bd467b62))
