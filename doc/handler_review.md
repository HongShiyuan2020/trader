# Handler Definition Review & Gap Analysis

> **Verdict:** **No — the current handler definitions in `src/handler/` are not yet enough.**
>
> Looking strictly at the **defined modules, handler functions, and signatures** (setting aside `todo!()` bodies and unimplemented DTOs), the current definitions cover only part of the system's domain. Several endpoints listed in `doc/api.md`, authentication flows implied by `CurrentUser`, and operations for existing entities (`PlanNode`, `UserPlan`, `Usage`) do not have handler definitions yet.

---

## 1. Currently Defined Handlers

| Module | Defined Functions | Signature Notes |
| :--- | :--- | :--- |
| `server_handler` | `create(user, Json<ServerCreateQuery>) -> Result<(StatusCode, Json<ServerCreateAns>), AppError>` | Covered |
| | `page(user, Query<ServerPageQuery>) -> Result<(StatusCode, Json<Page<ServerPageAns>>), AppError>` | Uses `Page<T>` wrapper |
| | `health_check(user, Path<i64>) -> Result<(StatusCode, Json<ServerHealthRes>), AppError>` | Named `health_check` |
| `node_handler` | `create(user, Json<NodeCreateQuery>) -> Result<Json<NodeCreateRes>, AppError>` | Covered |
| | `page(user, Query<NodePageQuery>) -> Result<Json<NodePageRes>, AppError>` | Does not use `Page<T>` |
| | `health(user, Path<i64>) -> Result<Json<NodeHealthRes>, AppError>` | Named `health` (vs `health_check`) |
| `plan_handler` | `create(user, Json<PlanCreateQuery>) -> Result<Json<PlanCreateRes>, AppError>` | Covered |
| | `page(user, Query<PlanPageQuery>) -> Result<Json<PlanPageRes>, AppError>` | Does not use `Page<T>` |
| | `subscribe(user, Json<PlanSubQuery>) -> Result<Json<PlanSubRes>, AppError>` | Covered |
| | `get_client_config(Path<String>, Query<ClientConfigGet>)` | **Missing return type** (`-> Result<..., AppError>`) |
| `user_handler` | `create(user, Json<UserCreateQuery>) -> Result<Json<UserCreateRes>, AppError>` | Covered |
| | `page(user, Query<UserPageQuery>) -> Result<Json<UserPageRes>, AppError>` | Does not use `Page<T>` |

---

## 2. Missing Handler Definitions

### 2.1 Missing Functions in Existing Modules

1. **`user_handler.rs` — Authentication & Lifecycle**
   - **`login`** (public, no `CurrentUser`): `CurrentUser` (`src/model/extension/current_user.rs`) expects `Authorization: Bearer <token>`, and `user_handler.rs` explicitly notes *"Currently admin user logining are needed."* There is no login handler definition to authenticate a user and issue a token.
   - **`me` / `profile`** (optional): Fetch the currently authenticated user's info.
   - **`update`**: E.g., change password or update user attributes.
   - **`delete`**: Remove or disable a user.

2. **`server_handler.rs` — Full CRUD (per `doc/api.md`)**
   - **`update`**: Explicitly listed in `doc/api.md` (edit name, IP/domain, SSH port/user/password/pubKey).
   - **`delete`**: Explicitly listed in `doc/api.md`.
   - **`get` / `detail`** (optional): Query a single server by `server_id`.

3. **`node_handler.rs` — Full CRUD & Lifecycle (per `doc/api.md`)**
   - **`update`**: Explicitly listed in `doc/api.md`.
   - **`delete`**: Explicitly listed in `doc/api.md` (also needed to clean up deployed proxy instances on the target server).
   - **`get` / `detail`** (optional): Query a single node by `node_id`.
   - **Lifecycle / control handlers** (optional, depending on product scope): e.g., `deploy` / `reinstall`, `start` / `stop` / `restart`, or `status` for managing the proxy service (e.g. hysteria2) after creation.

4. **`plan_handler.rs` — Plan CRUD & Relationship Operations**
   - **`update`**: Modify plan name or traffic quota (`Plan.total`).
   - **`delete`**: Retire or delete a plan.
   - **`PlanNode` management** (`src/model/entity/plan_node.rs`): No handler definitions exist to associate nodes with a plan (e.g., `bind_nodes` / `unbind_nodes` / `list_nodes` on a plan), unless node IDs are managed strictly inside `create`/`update` — even then, viewing a plan's nodes requires query support.
   - **`UserPlan` management** (`src/model/entity/user_plan.rs`): `subscribe` and `get_client_config` are defined, but there are no definitions to list a user's subscriptions (`my_plans` / `user_plans`) or cancel/revoke a subscription (`unsubscribe` / `revoke`).

---

### 2.2 Missing Handler Modules

5. **`usage_handler.rs` — Traffic Usage (`src/model/entity/usage.rs`)**
   - The `Usage` entity (`user_id`, `node_id`, `usage`) has a table initialized in `src/main.rs`, but no module exists in `src/handler/`.
   - Needed handler definitions:
     - **Query usage** (e.g., `user_usage` / `page` / `summary`): Check a user's consumed traffic vs. `Plan.total`.
     - **Report / sync usage** (if node agents push metrics via HTTP, or if admins trigger/inspect usage sync).

---

## 3. Issues in Current Signatures & Conventions

1. **Missing return type on `plan_handler::get_client_config`:**
   - Currently `pub async fn get_client_config(Path(c_key): Path<String>, Query(params): Query<ClientConfigGet>)` returns `()`. Since client configs (e.g., Clash/Hysteria2 YAML or URI lists) are typically plain text/YAML or downloadable files, its signature should explicitly specify a return type such as `Result<impl IntoResponse, AppError>` or `Result<String, AppError>`.
2. **Inconsistent pagination signatures:**
   - `server_handler::page` returns `Result<(StatusCode, Json<Page<ServerPageAns>>), AppError>`.
   - `node_handler::page`, `plan_handler::page`, and `user_handler::page` return `Result<Json<*PageRes>, AppError>` without using `Page<T>` or `StatusCode`. Using `Result<Json<Page<*PageRes>>, AppError>` (or `Result<(StatusCode, Json<Page<*PageRes>>), AppError>`) across all four would keep the API uniform.
3. **Inconsistent naming across modules:**
   - `server_handler::health_check` vs. `node_handler::health`.
   - `ServerCreateAns` vs. `NodeCreateRes` / `PlanCreateRes` / `UserCreateRes`.
4. **Admin vs. User extractor distinction:**
   - Every defined handler except `get_client_config` uses `CurrentUser`, with no separate extractor (e.g., `AdminUser`) or role distinction in the signature between admin endpoints (`server::*`, `node::*`, `user::create`, `plan::create`) and end-user endpoints (`plan::subscribe`, viewing own usage/plans).

---

## 4. Minimal Checklist to Make Definitions Complete

- **Auth (`user_handler`):** Add `login` (and optionally `me`, `logout`), plus `update` and `delete`.
- **CRUD parity (`doc/api.md`):** Add `update` and `delete` to `server_handler`, `node_handler`, and `plan_handler`.
- **Plan relations (`plan_handler` or dedicated module):** Add node-binding (`PlanNode`) and subscription-listing/revoking (`UserPlan`) definitions.
- **Usage (`usage_handler`):** Add a new handler module for querying (and optionally reporting) `Usage`.
- **Signature cleanup:** Add the return type to `plan_handler::get_client_config`, unify `Page<T>` return types, and standardize `Ans` vs `Res` and `health` vs `health_check` naming.
