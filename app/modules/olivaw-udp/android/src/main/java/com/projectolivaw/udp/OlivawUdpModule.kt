package com.projectolivaw.udp

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.util.Base64
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/**
 * One UDP socket to the drone, for `src/features/link/udpTransport.ts`.
 *
 * - The drone's access point has no internet, so Android keeps its default route on mobile
 *   data and a plain socket would send the drone's datagrams there. The socket is therefore
 *   **bound to the Wi-Fi network** when there is one (`Network.bindSocket`).
 * - The socket is connected to the drone's address, so only its datagrams are handed back.
 * - Datagrams cross to JavaScript as base64 text: a frame is at most 64 bytes, 50 times a
 *   second, so the cost does not matter and no typed-array bridging is relied on.
 */
class OlivawUdpModule : Module() {
  private val lock = Any()
  private var socket: DatagramSocket? = null
  private var worker: ExecutorService = Executors.newSingleThreadExecutor()

  override fun definition() = ModuleDefinition {
    Name("OlivawUdp")

    Events("datagram", "error")

    Function("open") { host: String, port: Int ->
      worker.execute { open(host, port) }
    }

    Function("send") { base64: String ->
      worker.execute { send(base64) }
    }

    Function("close") {
      worker.execute { close() }
    }

    OnDestroy {
      close()
    }
  }

  private fun report(e: Throwable) {
    sendEvent("error", mapOf("message" to (e.message ?: e.javaClass.simpleName)))
  }

  private fun bindToWifi(s: DatagramSocket) {
    val context = appContext.reactContext ?: return
    val cm = context.getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager ?: return
    @Suppress("DEPRECATION")
    val wifi = cm.allNetworks.firstOrNull {
      cm.getNetworkCapabilities(it)?.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) == true
    }
    wifi?.bindSocket(s)
  }

  private fun open(host: String, port: Int) {
    close()
    try {
      val s = DatagramSocket()
      bindToWifi(s)
      s.connect(InetAddress.getByName(host), port)
      synchronized(lock) { socket = s }
      Thread({ read(s) }, "olivaw-udp-read").apply { isDaemon = true }.start()
    } catch (e: Exception) {
      report(e)
    }
  }

  private fun read(s: DatagramSocket) {
    val buffer = ByteArray(256)
    val packet = DatagramPacket(buffer, buffer.size)
    while (!s.isClosed) {
      try {
        packet.length = buffer.size
        s.receive(packet)
        val text = Base64.encodeToString(packet.data, packet.offset, packet.length, Base64.NO_WRAP)
        sendEvent("datagram", mapOf("base64" to text))
      } catch (e: Exception) {
        // A closed socket ends the thread quietly. Anything else (the drone's port is not
        // open yet, the network went away) is reported and the loop goes on.
        if (s.isClosed) return
        report(e)
        try {
          Thread.sleep(200)
        } catch (_: InterruptedException) {
          return
        }
      }
    }
  }

  private fun send(base64: String) {
    val s = synchronized(lock) { socket } ?: return
    try {
      val bytes = Base64.decode(base64, Base64.NO_WRAP)
      s.send(DatagramPacket(bytes, bytes.size))
    } catch (e: Exception) {
      if (!s.isClosed) report(e)
    }
  }

  private fun close() {
    val s = synchronized(lock) {
      val old = socket
      socket = null
      old
    }
    try {
      s?.close()
    } catch (_: Exception) {
      // already closed
    }
  }
}
