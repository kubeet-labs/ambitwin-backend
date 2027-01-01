# Changelog

## [0.6.2-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/claims-gateway-v0.6.1-alpha...claims-gateway-v0.6.2-alpha) (2027-01-01)


### Features

* **members:** list the members of a domain with their names ([#759](https://github.com/kubeet-labs/ambitwin-backend/issues/759)) ([7f94ba0](https://github.com/kubeet-labs/ambitwin-backend/commit/7f94ba030fb8758c8b18ddedd45b76c0082953fc))


### Bug Fixes

* **gateway:** cap request bodies at 64 KiB and 30 s in the Go services ([#719](https://github.com/kubeet-labs/ambitwin-backend/issues/719)) ([bdfa342](https://github.com/kubeet-labs/ambitwin-backend/commit/bdfa342036a16ae476be19d88663e7c216ab3a4c))
* **gateway:** end sessions in Keycloak and check them on every renewal ([#717](https://github.com/kubeet-labs/ambitwin-backend/issues/717)) ([3eb1943](https://github.com/kubeet-labs/ambitwin-backend/commit/3eb1943b1fae2d95453ec91b543209ee6a2c4c0a))
* **gateway:** lock out password guessing and refuse weak passwords ([#716](https://github.com/kubeet-labs/ambitwin-backend/issues/716)) ([84f2205](https://github.com/kubeet-labs/ambitwin-backend/commit/84f2205c4ab11832a0b724a75c062e451e2f6268))
* **gateway:** read memberships again when the profile changes ([#708](https://github.com/kubeet-labs/ambitwin-backend/issues/708)) ([672fb66](https://github.com/kubeet-labs/ambitwin-backend/commit/672fb66042f98776e77564bf8fad8c0b4683923e))

## [0.6.1-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/claims-gateway-v0.6.0-alpha...claims-gateway-v0.6.1-alpha) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/coreos/go-oidc/v3 to v3.22.0 ([#624](https://github.com/kubeet-labs/ambitwin-backend/issues/624)) ([7a62fee](https://github.com/kubeet-labs/ambitwin-backend/commit/7a62fee5061e4552124210e205824d07d19078fd))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/go-chi/chi/v5 to v5.5.0 ([#625](https://github.com/kubeet-labs/ambitwin-backend/issues/625)) ([781a997](https://github.com/kubeet-labs/ambitwin-backend/commit/781a99718e486ef282e58f78847dfa6bf16dd9a9))
* **deps:** update module github.com/golang-jwt/jwt/v5 to v5.4.0 ([#626](https://github.com/kubeet-labs/ambitwin-backend/issues/626)) ([da87ca2](https://github.com/kubeet-labs/ambitwin-backend/commit/da87ca2b5790dee2e793b39b18bff2644a5f5aa3))
* **deps:** update module github.com/micahparks/jwkset to v0.13.0 ([#647](https://github.com/kubeet-labs/ambitwin-backend/issues/647)) ([0f5de02](https://github.com/kubeet-labs/ambitwin-backend/commit/0f5de02187678b5602a4c0cc1ff80cd89e05d472))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.8.2 ([#393](https://github.com/kubeet-labs/ambitwin-backend/issues/393)) ([99b5b9e](https://github.com/kubeet-labs/ambitwin-backend/commit/99b5b9ebefcd7595fcda41330f5d1dc21973a22b))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#523](https://github.com/kubeet-labs/ambitwin-backend/issues/523)) ([67090ec](https://github.com/kubeet-labs/ambitwin-backend/commit/67090ec3bc787c233fd41745eee62473d8d54759))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))

## [0.6.0](https://github.com/kubeet-labs/ambitwin-backend/compare/claims-gateway-v0.5.0...claims-gateway-v0.6.0) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/coreos/go-oidc/v3 to v3.22.0 ([#624](https://github.com/kubeet-labs/ambitwin-backend/issues/624)) ([7a62fee](https://github.com/kubeet-labs/ambitwin-backend/commit/7a62fee5061e4552124210e205824d07d19078fd))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/go-chi/chi/v5 to v5.5.0 ([#625](https://github.com/kubeet-labs/ambitwin-backend/issues/625)) ([781a997](https://github.com/kubeet-labs/ambitwin-backend/commit/781a99718e486ef282e58f78847dfa6bf16dd9a9))
* **deps:** update module github.com/golang-jwt/jwt/v5 to v5.4.0 ([#626](https://github.com/kubeet-labs/ambitwin-backend/issues/626)) ([da87ca2](https://github.com/kubeet-labs/ambitwin-backend/commit/da87ca2b5790dee2e793b39b18bff2644a5f5aa3))
* **deps:** update module github.com/micahparks/jwkset to v0.13.0 ([#647](https://github.com/kubeet-labs/ambitwin-backend/issues/647)) ([0f5de02](https://github.com/kubeet-labs/ambitwin-backend/commit/0f5de02187678b5602a4c0cc1ff80cd89e05d472))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.8.2 ([#393](https://github.com/kubeet-labs/ambitwin-backend/issues/393)) ([99b5b9e](https://github.com/kubeet-labs/ambitwin-backend/commit/99b5b9ebefcd7595fcda41330f5d1dc21973a22b))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#523](https://github.com/kubeet-labs/ambitwin-backend/issues/523)) ([67090ec](https://github.com/kubeet-labs/ambitwin-backend/commit/67090ec3bc787c233fd41745eee62473d8d54759))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))

## [0.5.0](https://github.com/kubeet-labs/ambitwin-backend/compare/claims-gateway-v0.4.0...claims-gateway-v0.5.0) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/coreos/go-oidc/v3 to v3.22.0 ([#624](https://github.com/kubeet-labs/ambitwin-backend/issues/624)) ([7a62fee](https://github.com/kubeet-labs/ambitwin-backend/commit/7a62fee5061e4552124210e205824d07d19078fd))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/go-chi/chi/v5 to v5.5.0 ([#625](https://github.com/kubeet-labs/ambitwin-backend/issues/625)) ([781a997](https://github.com/kubeet-labs/ambitwin-backend/commit/781a99718e486ef282e58f78847dfa6bf16dd9a9))
* **deps:** update module github.com/golang-jwt/jwt/v5 to v5.4.0 ([#626](https://github.com/kubeet-labs/ambitwin-backend/issues/626)) ([da87ca2](https://github.com/kubeet-labs/ambitwin-backend/commit/da87ca2b5790dee2e793b39b18bff2644a5f5aa3))
* **deps:** update module github.com/micahparks/jwkset to v0.13.0 ([#647](https://github.com/kubeet-labs/ambitwin-backend/issues/647)) ([0f5de02](https://github.com/kubeet-labs/ambitwin-backend/commit/0f5de02187678b5602a4c0cc1ff80cd89e05d472))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.8.2 ([#393](https://github.com/kubeet-labs/ambitwin-backend/issues/393)) ([99b5b9e](https://github.com/kubeet-labs/ambitwin-backend/commit/99b5b9ebefcd7595fcda41330f5d1dc21973a22b))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#523](https://github.com/kubeet-labs/ambitwin-backend/issues/523)) ([67090ec](https://github.com/kubeet-labs/ambitwin-backend/commit/67090ec3bc787c233fd41745eee62473d8d54759))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))

## [0.4.0](https://github.com/kubeet-labs/ambitwin-backend/compare/claims-gateway-v0.3.0...claims-gateway-v0.4.0) (2026-12-20)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.8.2 ([#393](https://github.com/kubeet-labs/ambitwin-backend/issues/393)) ([99b5b9e](https://github.com/kubeet-labs/ambitwin-backend/commit/99b5b9ebefcd7595fcda41330f5d1dc21973a22b))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#523](https://github.com/kubeet-labs/ambitwin-backend/issues/523)) ([67090ec](https://github.com/kubeet-labs/ambitwin-backend/commit/67090ec3bc787c233fd41745eee62473d8d54759))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))

## [0.3.0](https://github.com/kubeet-labs/ambitwin-backend/compare/claims-gateway-v0.2.0...claims-gateway-v0.3.0) (2026-12-20)


### Features

* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.8.2 ([#393](https://github.com/kubeet-labs/ambitwin-backend/issues/393)) ([99b5b9e](https://github.com/kubeet-labs/ambitwin-backend/commit/99b5b9ebefcd7595fcda41330f5d1dc21973a22b))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#523](https://github.com/kubeet-labs/ambitwin-backend/issues/523)) ([67090ec](https://github.com/kubeet-labs/ambitwin-backend/commit/67090ec3bc787c233fd41745eee62473d8d54759))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))

## [0.2.0](https://github.com/kubeet-labs/ambitwin-backend/compare/claims-gateway-v0.1.0...claims-gateway-v0.2.0) (2026-12-19)


### Features

* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* **ci:** build tenancy and claims-gateway again, filter CI by depends_on ([#501](https://github.com/kubeet-labs/ambitwin-backend/issues/501)) ([e486c55](https://github.com/kubeet-labs/ambitwin-backend/commit/e486c55050b8c1fdeda8f2ca4a79d46efa519410))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** update module github.com/go-chi/chi/v5 to v5.3.2 ([#392](https://github.com/kubeet-labs/ambitwin-backend/issues/392)) ([38b921d](https://github.com/kubeet-labs/ambitwin-backend/commit/38b921d170ed24e67f8d7e302f54e85d004d921e))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.8.2 ([#393](https://github.com/kubeet-labs/ambitwin-backend/issues/393)) ([99b5b9e](https://github.com/kubeet-labs/ambitwin-backend/commit/99b5b9ebefcd7595fcda41330f5d1dc21973a22b))
* **deps:** update module github.com/micahparks/keyfunc/v3 to v3.9.2 ([#523](https://github.com/kubeet-labs/ambitwin-backend/issues/523)) ([67090ec](https://github.com/kubeet-labs/ambitwin-backend/commit/67090ec3bc787c233fd41745eee62473d8d54759))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
