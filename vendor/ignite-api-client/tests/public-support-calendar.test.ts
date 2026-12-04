import { describe, expect, test } from "bun:test";
import {
  IgniteClient,
  type HolidayCalendarResponse,
  type PublicSupportHoursResponse,
} from "../src/index.js";

function mockClient(body: HolidayCalendarResponse | PublicSupportHoursResponse) {
  const requests: URL[] = [];
  const fetcher: typeof fetch = Object.assign(
    async (input: string | URL | Request) => {
      requests.push(new URL(input instanceof Request ? input.url : input));
      return Response.json(body);
    },
    { preconnect: fetch.preconnect },
  );
  return {
    requests,
    client: new IgniteClient({ baseUrl: "https://api.example.test", fetch: fetcher }),
  };
}

describe("public support calendar contract", () => {
  test("forwards every optional calendar query to the host-root endpoint", async () => {
    const body: HolidayCalendarResponse = {
      success: true,
      countries: [{ code: "DE", name: "Germany" }],
      states: [{ code: "BY", name: "Bavaria" }],
      regions: [],
      nextHoliday: {
        date: "2026-12-25",
        name: "Christmas Day",
        nameDe: "Erster Weihnachtstag",
        nameEn: "Christmas Day",
      },
    };
    const { client, requests } = mockClient(body);
    const query = { country: "DE", state: "BY", region: "", lang: "en", timezone: "Europe/Berlin" };
    expect(await client.publicApi.holidayCalendar(query)).toEqual(body);
    expect(requests[0]?.pathname).toBe("/public/holiday-calendar");
    for (const [key, value] of Object.entries(query)) {
      expect(requests[0]?.searchParams.get(key)).toBe(value);
    }
  });

  test("preserves the no-location empty subdivisions and null preview", async () => {
    const body: HolidayCalendarResponse = {
      success: true,
      countries: [{ code: "DE", name: "Germany" }],
      states: [],
      regions: [],
      nextHoliday: null,
    };
    const { client, requests } = mockClient(body);
    expect(await client.publicApi.holidayCalendar()).toEqual(body);
    expect(requests[0]?.search).toBe("");
  });

  test("preserves holiday fields and closed hours without client-side derivation", async () => {
    const body: PublicSupportHoursResponse = {
      success: true,
      supportHours: {
        timezone: "Europe/Berlin",
        weekdays: "08:00-18:00",
        saturday: "",
        sunday: "",
        holidaysEnabled: true,
        holidays: ["2026-12-25"],
        holidayHours: "",
        holidayCountry: "DE",
        holidayState: "BY",
        holidayRegion: "",
        nextHoliday: { date: "2026-12-25", name: "Christmas Day" },
      },
    };
    const { client, requests } = mockClient(body);
    expect(await client.publicApi.supportHours()).toEqual(body);
    expect(requests[0]?.pathname).toBe("/public/support-hours");
  });

  test("accepts older support responses without the optional calendar fields", async () => {
    const body: PublicSupportHoursResponse = {
      success: true,
      supportHours: {
        timezone: "Europe/Berlin",
        weekdays: "08:00-18:00",
        saturday: "09:00-14:00",
        sunday: "",
        holidaysEnabled: false,
        holidays: [],
      },
    };
    const { client } = mockClient(body);
    expect((await client.publicApi.supportHours()).supportHours.nextHoliday).toBeUndefined();
  });
});
