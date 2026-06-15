import { describe, expect, it } from "vitest";
import {
  appendTranscript,
  countWords,
  formatWordCount,
} from "../src/shared/ui";

describe("countWords", () => {
  it("counts zero for empty / whitespace", () => {
    expect(countWords("")).toBe(0);
    expect(countWords("   \n ")).toBe(0);
  });

  it("counts words split on whitespace runs", () => {
    expect(countWords("hello")).toBe(1);
    expect(countWords("hello   world")).toBe(2);
    expect(countWords(" the quick brown fox ")).toBe(4);
  });
});

describe("formatWordCount", () => {
  it("pluralizes correctly (V1 behavior)", () => {
    expect(formatWordCount("")).toBe("0 words");
    expect(formatWordCount("hi")).toBe("1 word");
    expect(formatWordCount("hi there")).toBe("2 words");
  });
});

describe("appendTranscript", () => {
  it("does not prepend a space to an empty buffer", () => {
    expect(appendTranscript("", "hello")).toBe("hello");
  });

  it("inserts a single separating space", () => {
    expect(appendTranscript("hello", "world")).toBe("hello world");
  });

  it("does not double up spaces or newlines", () => {
    expect(appendTranscript("hello ", "world")).toBe("hello world");
    expect(appendTranscript("hello\n", "world")).toBe("hello\nworld");
  });
});
