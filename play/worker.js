// The worker of the page. It runs `bearhug` once for each message it gets, away
// from the page, so that the page stays awake and can end a run.
importScripts('wasi.js');

self.onmessage = (e) => {
    const job = e.data;
    job.write = (fd, text) => self.postMessage({ fd, text });
    self.postMessage({ end: bearhugRun(job.module, job) });
};
