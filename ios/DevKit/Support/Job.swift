// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

extension Error {
    /// The engines word their errors for the user.
    var reason: String {
        if case .Failed(let reason)? = self as? ToolError { return reason }
        return localizedDescription
    }
}

/// Runs a blocking engine on a thread of its own, away from Swift's small shared pool.
func offMain<T: Sendable>(_ work: @escaping @Sendable () throws -> T) async throws -> T {
    try await withCheckedThrowingContinuation { continuation in
        DispatchQueue.global(qos: .userInitiated).async {
            continuation.resume(with: Result(catching: work))
        }
    }
}

/// One slow operation of a screen: running, then a result or an error. Starting again or
/// stopping drops the answer of the previous run.
@MainActor @Observable
final class Job<Output: Sendable> {
    private(set) var output: Output?
    private(set) var error: String?
    private(set) var running = false
    private var run = 0

    func start(_ work: @escaping @Sendable () async throws -> Output) {
        run += 1
        let current = run
        running = true
        output = nil
        error = nil
        Task {
            let result: Result<Output, Error>
            do { result = .success(try await work()) } catch { result = .failure(error) }
            guard current == run else { return }
            running = false
            switch result {
            case .success(let value): output = value
            case .failure(let problem): error = problem.reason
            }
        }
    }

    func start(blocking work: @escaping @Sendable () throws -> Output) {
        start { try await offMain(work) }
    }

    func stop() {
        run += 1
        running = false
    }
}
