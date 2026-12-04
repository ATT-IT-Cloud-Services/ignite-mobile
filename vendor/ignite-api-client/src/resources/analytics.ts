import { ResourceClient } from "../resource-client.js";
import type { QueryParams } from "../types.js";

/** Generated from apps/backend/app/openapi.generated.json. */
export class AnalyticsResource extends ResourceClient {
  /**
   * @generated POST /analytics/collect
   */
  collect(body?: Record<string, unknown>) {
    return this.post<Record<string, unknown>>(`/analytics/collect`, body);
  }

  /**
   * @generated GET /analytics/status
   */
  status(query?: QueryParams) {
    return this.get<Record<string, unknown>>(`/analytics/status`, query);
  }
}
