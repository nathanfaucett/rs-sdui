import assert from "node:assert/strict";
import { test } from "node:test";
import { flushSync } from "svelte";
import AudioPlayerView from "../dist/components/AudioPlayerView.svelte";
import ImageView from "../dist/components/ImageView.svelte";
import VideoView from "../dist/components/VideoView.svelte";
import { document } from "./dom.js";
import ViewHarness from "./fixtures/ViewHarness.svelte";
import { mountView } from "./view-helpers.js";

test("Image implements every fit and size variant with reactive safe URLs", async (t) => {
  const app = await mountView(t, ViewHarness, {
    view: ImageView,
    props: { url: "  /images/photo.png  ", description: "A photo", weight: 2 },
  });
  const image = document.querySelector("[data-a2ui-image]");
  assert.ok(image);
  assert.equal(image.getAttribute("src"), "/images/photo.png");
  assert.equal(image.getAttribute("alt"), "A photo");
  assert.match(image.className, /object-fill/);
  assert.match(image.className, /max-w-full/);
  assert.match(image.className, /w-64/);
  assert.match(image.className, /h-auto/);
  assert.doesNotMatch(image.className, /size-64/);
  assert.equal(image.style.getPropertyValue("--a2ui-weight"), "2");

  const fits = {
    contain: "object-contain",
    cover: "object-cover",
    fill: "object-fill",
    none: "object-none",
    scaleDown: "object-scale-down",
  };
  for (const [fit, className] of Object.entries(fits)) {
    app.update({ url: "/images/photo.png", fit, variant: "mediumFeature" });
    flushSync();
    assert.match(image.className, new RegExp(className));
  }

  const variants = {
    icon: ["size-6"],
    avatar: ["rounded-full", "size-10"],
    smallFeature: ["max-w-24", "w-24", "h-auto"],
    mediumFeature: ["max-w-full", "w-64", "h-auto"],
    largeFeature: ["max-h-96", "w-96", "h-auto"],
    header: ["h-48", "w-full"],
  };
  for (const [variant, classNames] of Object.entries(variants)) {
    app.update({ url: "/images/photo.png", fit: "cover", variant });
    flushSync();
    for (const className of classNames) {
      assert.match(image.className, new RegExp(className));
    }
  }

  app.update({
    url: "javascript:alert(1)",
    description: "Ignored by the explicit empty label",
    accessibility: {
      label: "",
      description: "More detail",
      hidden: true,
      live: "polite",
    },
  });
  flushSync();
  assert.equal(image.hasAttribute("src"), false);
  assert.equal(image.getAttribute("alt"), "");
  assert.equal(image.getAttribute("aria-description"), "More detail");
  assert.equal(image.hidden, true);
  assert.equal(image.hasAttribute("inert"), true);
  assert.equal(image.getAttribute("aria-live"), "polite");
});

test("Video sanitizes media and poster URLs and updates accessibility", async (t) => {
  const app = await mountView(t, ViewHarness, {
    view: VideoView,
    props: {
      url: "  https://example.com/movie.mp4  ",
      posterUrl: " /poster.png ",
      weight: 3,
      accessibility: {
        label: "Demo",
        description: "A short demo",
        live: "polite",
      },
    },
  });
  const video = document.querySelector("[data-a2ui-video]");
  assert.ok(video);
  assert.equal(video.controls, true);
  assert.equal(video.getAttribute("src"), "https://example.com/movie.mp4");
  assert.equal(video.getAttribute("poster"), "/poster.png");
  assert.equal(video.getAttribute("aria-label"), "Demo");
  assert.equal(video.getAttribute("aria-description"), "A short demo");
  assert.equal(video.style.getPropertyValue("--a2ui-weight"), "3");

  app.update({
    url: "javascript:alert(1)",
    posterUrl: "javascript:alert(1)",
    accessibility: { hidden: true },
  });
  flushSync();
  assert.equal(video.hasAttribute("src"), false);
  assert.equal(video.hasAttribute("poster"), false);
  assert.equal(video.hidden, true);
  assert.equal(video.hasAttribute("inert"), true);
});

test("AudioPlayer exposes descriptions, label overrides, and safe URLs", async (t) => {
  const first = await mountView(t, ViewHarness, {
    view: AudioPlayerView,
    props: { url: " /audio.mp3 ", description: "Morning briefing", weight: 1 },
  });
  const second = await mountView(t, AudioPlayerView, {
    url: "https://example.com/other.mp3",
    description: "Visible but not the accessible name",
    accessibility: { label: "Second recording", description: "More detail" },
  });
  assert.ok(first && second);
  const players = document.querySelectorAll("[data-a2ui-audio-player]");
  const audio = document.querySelectorAll("audio");
  assert.equal(audio.length, 2);
  const labelledBy = audio[0].getAttribute("aria-labelledby");
  assert.ok(labelledBy);
  assert.equal(document.getElementById(labelledBy).textContent, "Morning briefing");
  assert.equal(audio[1].hasAttribute("aria-labelledby"), false);
  assert.equal(audio[1].getAttribute("aria-label"), "Second recording");
  assert.equal(audio[1].getAttribute("aria-description"), "More detail");
  assert.notEqual(labelledBy, audio[1].getAttribute("aria-labelledby"));
  assert.equal(audio[0].getAttribute("src"), "/audio.mp3");
  assert.equal(audio[0].controls, true);

  first.update({
    url: "javascript:alert(1)",
    description: "",
    accessibility: { hidden: true },
  });
  flushSync();
  assert.equal(audio[0].hasAttribute("src"), false);
  assert.equal(audio[0].hasAttribute("aria-labelledby"), false);
  assert.equal(players[0].querySelector("[id]"), null);
  assert.equal(players[0].hidden, true);
});
