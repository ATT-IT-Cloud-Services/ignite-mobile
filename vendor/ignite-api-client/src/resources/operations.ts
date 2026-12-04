import { ResourceClient } from "../resource-client.js";
import type { QueryParams } from "../types.js";

/** Generated from apps/backend/app/openapi.generated.json. */
export class OperationsResource extends ResourceClient {
  /**
   * @generated GET /operations
   */
  list(query?: QueryParams) {
    return this.get<Record<string, unknown>>(`/operations`, query);
  }

  /**
   * @generated POST /operations/[taskId]/dismiss
   */
  dismiss(taskId: string, body?: Record<string, unknown>) {
    return this.post<Record<string, unknown>>(`/operations/${encodeURIComponent(taskId)}/dismiss`, body);
  }
}
