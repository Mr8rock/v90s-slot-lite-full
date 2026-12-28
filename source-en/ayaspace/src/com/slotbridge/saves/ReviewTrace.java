package com.slotbridge.saves;

final class ReviewTrace {
    private static final long START = System.nanoTime();
    static void log(String event) {
        long ms = (System.nanoTime() - START) / 1_000_000L;
        System.err.println("[review-trace +" + ms + "ms] " + event);
    }
    private ReviewTrace() {}
}
