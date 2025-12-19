# Controllers (API-call controllers only)

Purpose

- This folder must contain only controllers whose primary job is to perform or orchestrate external API calls (HTTP, gRPC, third-party services).

Scope

- Include controllers that transform incoming HTTP requests, invoke external APIs/services, and return formatted HTTP responses.
- Do NOT put business/domain logic, DB access, or utility functions here — delegate to services/modules.

Guidelines

- Keep controllers thin: validate input, call service/adapters, map responses, handle errors, set HTTP status codes.
- Use async/await and centralized error handling.
- No environment-sensitive side effects; use injected clients/adapters for external calls to allow testing.

Naming

- Use verb-based filenames: fetchUserController.js, createPaymentController.ts, proxyOrdersController.js.

Structure

- Export a single handler function per file: (req, res, next) => Promise<void>.
- Accept dependencies via parameters or module-level imports that can be stubbed/mocked.

Error handling & logging

- Normalize and rethrow or pass to next(err) for centralized middleware.
- Log only contextual information; avoid sensitive data.

Testing

- Mock external API clients/adapters.
- Write unit tests for request->service->response flow and error paths.

Example

```js
// fetchUserController.js
module.exports = async function fetchUserController(req, res, next) {
  try {
    const user = await req.services.userApi.getUser(req.params.id);
    res.json(user);
  } catch (err) {
    next(err);
  }
};
```
