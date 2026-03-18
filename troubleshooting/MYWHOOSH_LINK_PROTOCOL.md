# MyWhoosh Link protocol (from capture)

## Who connects to whom

- **MyWhoosh (game)** = TCP **client** (initiator).
- **Link app / our bridge** = TCP **server** on port **21587**.

So the game connects to the bridge; the bridge only listens.

## Handshake (from stream 51)

1. **Client (MyWhoosh)** connects, then sends large JSON messages:
   - `"connectAppSendMessageType": "Authentication"` (includes `authId`, capabilities like `fWriteGrade`, `fLiveStats`, etc.).
   - `"connectAppSendMessageType": "RequestConnectedDevices"`.

2. **Server (Link)** must reply with:
   - `{"ConnectedDevices":[],"MessageType":"ConnectedDevicesList"}` (61 bytes in capture).

3. Client periodically sends `RequestConnectedDevices` and `WriteLiveStats`; server keeps replying with `ConnectedDevicesList`.

## Why our bridge was ignored

We never sent this reply. We only sent control JSON when the user pressed a button. MyWhoosh was waiting for `ConnectedDevicesList` and likely never considered the connection “ready” (or closed it), so it never showed us as Link and never used our control messages.

## Fix

On each new client connection, the bridge should:

1. Send at least once: `{"ConnectedDevices":[],"MessageType":"ConnectedDevicesList"}\n`.
2. Optionally read from the client in a loop (discard or handle) so the socket doesn’t fill and block.

Control messages we already send (e.g. `{"MessageType":"Controls","InGameControls":{"GearShifting":"1"}}`) match the format seen in the capture and can stay as-is once the handshake is in place.

---

## Discovery: why the game talks to the phone, not the PC

MyWhoosh likely uses **server-mediated discovery**, not local discovery (e.g. mDNS):

- The **Link app on the phone** registers its local IP (e.g. `192.168.1.12`) with MyWhoosh’s backend when it pairs.
- The **game** asks the same backend “where is this user’s Link?” and gets back that IP.
- The game then connects to **that** IP:21587 (the phone). It does not scan the LAN for other Link servers.

So if you run our bridge only on the PC, the game has no way to know—the server still says “Link is at the phone’s IP.” Restarting the game doesn’t help; the backend keeps returning the phone.

**Why the old repo (BikeControl) did it on the phone:** the phone is already the registered Link endpoint. Running a small stub on the phone that speaks the Link protocol and bridges to BLE (or to the game) fits the model. No need to change what the server thinks.

**Workarounds if you want the bridge on the PC only:**

- **Manual “Link IP” in the game** (if it exists): point it at the PC’s IP so the game connects to our bridge instead of the phone.
- **Ugly but functional:** make the PC answer as the phone’s old IP (e.g. give the PC a second address `192.168.1.12`, or use router DNS/NAT so the phone’s hostname or that IP forwards to the PC). Then the game’s “connect to .12” hits the PC. Downside: the phone can’t use that IP at the same time; easy to break after reboot or IP changes.

Keep this in mind when debugging “game won’t connect to the bridge” issues.
