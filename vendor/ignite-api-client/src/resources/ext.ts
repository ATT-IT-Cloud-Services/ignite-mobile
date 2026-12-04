import { ResourceClient } from "../resource-client.js";
import type { QueryParams } from "../types.js";

/** Generated from apps/backend/app/openapi.generated.json. */
export class ExtResource extends ResourceClient {
  /**
   * @generated DELETE /ext/[...path]
   */
  remove(wildcard: string, query?: QueryParams, body?: Record<string, unknown>) {
    return this.del<Record<string, unknown>>(`/ext/${wildcard.replace(/^\//, "")}`, query, body);
  }

  /**
   * @generated GET /ext/[...path]
   */
  find(wildcard: string, query?: QueryParams) {
    return this.get<Record<string, unknown>>(`/ext/${wildcard.replace(/^\//, "")}`, query);
  }

  /**
   * @generated PATCH /ext/[...path]
   */
  update(wildcard: string, body?: Record<string, unknown>) {
    return this.patch<Record<string, unknown>>(`/ext/${wildcard.replace(/^\//, "")}`, body);
  }

  /**
   * @generated POST /ext/[...path]
   */
  create(wildcard: string, body?: Record<string, unknown>) {
    return this.post<Record<string, unknown>>(`/ext/${wildcard.replace(/^\//, "")}`, body);
  }

  /**
   * @generated PUT /ext/[...path]
   */
  replace(wildcard: string, body?: Record<string, unknown>) {
    return this.put<Record<string, unknown>>(`/ext/${wildcard.replace(/^\//, "")}`, body);
  }
}
