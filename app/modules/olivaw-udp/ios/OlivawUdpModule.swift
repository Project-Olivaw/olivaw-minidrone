import ExpoModulesCore
import Network

/// One UDP socket to the drone, for `src/features/link/udpTransport.ts`.
///
/// - `NWConnection` over UDP is "connected": it sends to one host and port and only hands
///   back datagrams from there, which is all the drone link needs.
/// - The first datagram makes iOS ask for the Local Network permission. There is no API that
///   reports that permission; a refusal shows up as the connection waiting with an error,
///   which is passed on as an `error` event.
/// - Datagrams cross to JavaScript as base64 text. A frame is at most 64 bytes, 50 times a
///   second, so the cost does not matter and no typed-array bridging is relied on.
public class OlivawUdpModule: Module {
  private let queue = DispatchQueue(label: "com.projectolivaw.udp")
  private var connection: NWConnection?

  public func definition() -> ModuleDefinition {
    Name("OlivawUdp")

    Events("datagram", "error")

    Function("open") { (host: String, port: Int) in
      self.queue.async { self.open(host: host, port: port) }
    }

    Function("send") { (base64: String) in
      guard let data = Data(base64Encoded: base64) else { return }
      self.queue.async { self.send(data) }
    }

    Function("close") {
      self.queue.async { self.close() }
    }

    OnDestroy {
      self.queue.async { self.close() }
    }
  }

  private func open(host: String, port: Int) {
    close()
    guard port > 0, port <= 65535, let nwPort = NWEndpoint.Port(rawValue: UInt16(port)) else {
      sendEvent("error", ["message": "Bad port \(port)"])
      return
    }
    let params = NWParameters.udp
    params.allowLocalEndpointReuse = true
    let c = NWConnection(host: NWEndpoint.Host(host), port: nwPort, using: params)
    connection = c
    c.stateUpdateHandler = { [weak self, weak c] state in
      guard let self, let c, c === self.connection else { return }
      switch state {
      case .waiting(let error), .failed(let error):
        self.sendEvent("error", ["message": error.localizedDescription])
      default:
        break
      }
    }
    c.start(queue: queue)
    receive(on: c)
  }

  private func receive(on c: NWConnection) {
    c.receiveMessage { [weak self, weak c] data, _, _, error in
      guard let self, let c, c === self.connection else { return }
      if let data, !data.isEmpty {
        self.sendEvent("datagram", ["base64": data.base64EncodedString()])
      }
      // An error here means the connection is finished; `stateUpdateHandler` reports it.
      if error == nil {
        self.receive(on: c)
      }
    }
  }

  private func send(_ data: Data) {
    guard let c = connection else { return }
    c.send(content: data, completion: .contentProcessed { [weak self, weak c] error in
      guard let self, let c, c === self.connection, let error else { return }
      self.sendEvent("error", ["message": error.localizedDescription])
    })
  }

  private func close() {
    connection?.cancel()
    connection = nil
  }
}
