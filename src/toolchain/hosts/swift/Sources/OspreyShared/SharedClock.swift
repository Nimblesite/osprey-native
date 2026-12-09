import Foundation
import QuartzCore

#if os(macOS)
import AppKit
#elseif os(iOS)
import UIKit
#endif

// Implements [UI-SCENE]'s frame half: the display link an `animate` ask turns on. While it
// runs, every display refresh reaches the application as a `frame` event, `elapsed` seconds
// after the last — the first 1/60th of a second, and never more than a tenth, so a window the
// system paused cannot deliver a jump the application did not ask for.

/// The host's frame clock, off until an `animate` ask turns it on.
@MainActor
final class SharedClock {
    typealias Tick = @MainActor (Double) -> Void
    typealias Subscribe = @MainActor (@escaping Tick) -> (() -> Void)?

    var onTick: Tick?
    private let subscribe: Subscribe
    private var cancel: (() -> Void)?
    private var last: Double?

    init(subscribe: @escaping Subscribe = SharedClock.displayRefreshes) {
        self.subscribe = subscribe
    }

    isolated deinit { cancel?() }

    /// Adds one display link while active. A missing screen can be retried on the next start.
    func setRunning(_ on: Bool) {
        guard on != (cancel != nil) else { return }
        last = nil
        if on {
            cancel = subscribe { [weak self] at in self?.arrive(at) }
        } else {
            cancel?()
            cancel = nil
        }
    }

    private func arrive(_ at: Double) {
        guard cancel != nil else { return }
        let elapsed = last.map { min(at - $0, 0.1) } ?? (1.0 / 60)
        last = at
        onTick?(elapsed)
    }

    private static func displayRefreshes(_ tick: @escaping Tick) -> (() -> Void)? {
        let proxy = ClockProxy(tick)
        #if os(macOS)
        guard let link = NSScreen.main?.displayLink(target: proxy, selector: #selector(ClockProxy.tick)) else { return nil }
        #else
        let link = CADisplayLink(target: proxy, selector: #selector(ClockProxy.tick))
        #endif
        link.add(to: .main, forMode: .common)
        return { link.invalidate() }
    }

    @MainActor
    private final class ClockProxy: NSObject {
        private let receive: Tick
        init(_ receive: @escaping Tick) { self.receive = receive }
        @objc func tick(_ link: CADisplayLink) { receive(link.timestamp) }
    }
}
