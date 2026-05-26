import http from "k6/http";
import { check, sleep } from "k6";

export const options = {
  stages: [
    { duration: "30s", target: 10 }, // yavaş başla
    { duration: "1m", target: 50 }, // yük artır
    { duration: "30s", target: 100 }, // peak
    { duration: "30s", target: 0 }, // düşür
  ],
  thresholds: {
    http_req_duration: ["p(95)<500"], // %95 istek 500ms altında
    http_req_failed: ["rate<0.01"], // hata oranı %1 altında
  },
};

export default function () {
  const res = http.post(
    "http://localhost:3000/jobs",
    JSON.stringify({
      payload: {
        type: "webhook_dispatch",
        url: "https://httpbin.org/post",
        payload: { event: "load_test" },
        secret: null,
      },
    }),
    { headers: { "Content-Type": "application/json" } },
  );

  check(res, {
    "status is 200": (r) => r.status === 200,
  });

  sleep(0.1);
}
