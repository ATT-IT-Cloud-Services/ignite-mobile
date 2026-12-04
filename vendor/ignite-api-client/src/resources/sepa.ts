import { ResourceClient } from "../resource-client.js";
import type { QueryParams } from "../types.js";

/** Generated from apps/backend/app/openapi.generated.json. */
export class SepaResource extends ResourceClient {
  /**
   * @generated GET /sepa/config
   */
  config(query?: QueryParams) {
    return this.get<Record<string, unknown>>(`/sepa/config`, query);
  }

  /**
   * @generated GET /sepa/mandates
   */
  mandates(query?: QueryParams) {
    return this.get<Record<string, unknown>>(`/sepa/mandates`, query);
  }

  /**
   * @generated POST /sepa/mandates
   */
  postMandates(body?: Record<string, unknown>) {
    return this.post<Record<string, unknown>>(`/sepa/mandates`, body);
  }

  /**
   * @generated GET /sepa/mandates/[id]
   */
  getMandates(id: string, query?: QueryParams) {
    return this.get<Record<string, unknown>>(`/sepa/mandates/${encodeURIComponent(id)}`, query);
  }

  /**
   * @generated POST /sepa/mandates/[id]/revoke
   */
  mandatesRevoke(id: string, body?: Record<string, unknown>) {
    return this.post<Record<string, unknown>>(`/sepa/mandates/${encodeURIComponent(id)}/revoke`, body);
  }

  /**
   * @generated POST /sepa/mandates/preview
   */
  mandatesPreview(body?: Record<string, unknown>) {
    return this.post<Record<string, unknown>>(`/sepa/mandates/preview`, body);
  }

  /**
   * @generated POST /sepa/mandates/vop
   */
  mandatesVop(body?: Record<string, unknown>) {
    return this.post<Record<string, unknown>>(`/sepa/mandates/vop`, body);
  }
}
