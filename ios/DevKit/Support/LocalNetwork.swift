// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import Foundation
import Network

/// The local network the phone is on, as far as iOS tells.
struct LocalNetwork: Equatable, Sendable {
    var address: String
    var prefix: UInt8
    var interface: String
    var gateway: String
    var dnsServers: [String]

    /// Nil without Wi-Fi or Ethernet: a mobile network has no neighbours to look for.
    static func current() async -> LocalNetwork? {
        guard let own = ownAddress() else { return nil }
        // The usual router address, unless iOS names the real one.
        let guess = own.address.split(separator: ".").prefix(3).joined(separator: ".") + ".1"
        return LocalNetwork(
            address: own.address,
            prefix: own.prefix,
            interface: own.interface,
            gateway: await gateway() ?? guess,
            dnsServers: systemDNSServers()
        )
    }

    private static func ownAddress() -> (address: String, prefix: UInt8, interface: String)? {
        var list: UnsafeMutablePointer<ifaddrs>?
        guard getifaddrs(&list) == 0 else { return nil }
        defer { freeifaddrs(list) }
        var found: [(address: String, prefix: UInt8, interface: String)] = []
        for item in sequence(first: list, next: { $0?.pointee.ifa_next }).compactMap({ $0?.pointee }) {
            let name = String(cString: item.ifa_name)
            // en0 is Wi-Fi, the other en interfaces are adapters.
            guard name.hasPrefix("en"), Int32(item.ifa_flags) & IFF_UP != 0,
                  let address = item.ifa_addr, address.pointee.sa_family == sa_family_t(AF_INET),
                  let mask = item.ifa_netmask, let text = numeric(address) else { continue }
            let bits = mask.withMemoryRebound(to: sockaddr_in.self, capacity: 1) { $0.pointee.sin_addr.s_addr }
            found.append((text, UInt8(bits.nonzeroBitCount), name))
        }
        return found.first { $0.interface == "en0" } ?? found.first
    }

    private static func gateway() async -> String? {
        for await path in NWPathMonitor() {
            for case .hostPort(host: .ipv4(let address), port: _) in path.gateways {
                return "\(address)".split(separator: "%").first.map(String.init)
            }
            return nil
        }
        return nil
    }

    private static func systemDNSServers() -> [String] {
        var state = __res_9_state.init() // Without init this names a C function.
        guard res_9_ninit(&state) == 0 else { return [] }
        defer { res_9_ndestroy(&state) }
        var servers = [res_9_sockaddr_union](repeating: res_9_sockaddr_union(), count: 8)
        let count = Int(res_9_getservers(&state, &servers, Int32(servers.count)))
        return servers.prefix(max(count, 0)).compactMap { server in
            withUnsafePointer(to: server) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { numeric($0) }
            }
        }
        // A link-local server needs a zone, which the lookup engine cannot name.
        .filter { !$0.lowercased().hasPrefix("fe80") }
    }

    private static func numeric(_ address: UnsafePointer<sockaddr>) -> String? {
        var host = [CChar](repeating: 0, count: Int(NI_MAXHOST))
        let length = socklen_t(address.pointee.sa_len)
        guard length > 0, getnameinfo(address, length, &host, socklen_t(host.count), nil, 0, NI_NUMERICHOST) == 0
        else { return nil }
        return String(decoding: host.prefix { $0 != 0 }.map(UInt8.init(bitPattern:)), as: UTF8.self)
    }
}
