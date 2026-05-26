import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  vus: 10,
  duration: "30s",
};

const BASE_URL = "http://localhost:3000";

const payloads = [
  {
    payload: {
      type: "webhook_dispatch",
      url: "https://httpbin.org/post",
      payload: { event: "user.created", user_id: "123" },
      secret: null,
    },
  },
  {
    payload: {
      type: "send_email",
      from: null,
      to: "test@example.com",
      subject: "k6 test",
      body: "Load test email",
    },
  },
  {
    payload: {
      type: "generate_report",
      user_id: "user-123",
      date_range: "2026-05-26",
      format: "csv",
    },
  },
];

export default function () {
  const payload = payloads[Math.floor(Math.random() * payloads.length)];

  const res = http.post(`${BASE_URL}/jobs`, JSON.stringify(payload), {
    headers: { "Content-Type": "application/json" },
  });

  check(res, {
    "status is 200": (r) => r.status === 200,
    "has job id": (r) => JSON.parse(r.body).id !== undefined,
  });

  sleep(0.1);
}
