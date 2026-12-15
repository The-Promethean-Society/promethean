import ctypes, http.server, json, pathlib, socketserver, urllib.parse
class Packet(ctypes.Structure):
    _fields_ = [("chain_height",ctypes.c_uint64),("state_elements",ctypes.c_uint32),("parity_equilibrium_bp",ctypes.c_uint16),
                ("effective_presence_bp",ctypes.c_uint16),("locale_winners",ctypes.c_uint16),("sybils_clamped",ctypes.c_uint16),
                ("mmr_bytes",ctypes.c_uint32),("daily_prom_issuance",ctypes.c_uint64),("uvt_envelope",ctypes.c_uint64),
                ("watch_coupled",ctypes.c_uint8),("glasses_coupled",ctypes.c_uint8),("unit_root_prefix",ctypes.c_uint8*8)]
lib = ctypes.CDLL(str(pathlib.Path("target/release/libpromethean_ffi.dylib").resolve()))
lib.prom_hydrate_state.argtypes = [ctypes.c_uint8, ctypes.c_uint16, ctypes.c_uint32, ctypes.c_uint8, ctypes.c_uint8]
lib.prom_hydrate_state.restype = Packet

ELEMENTS = [
    {"s":"SOLAR","k":"10.5k","usd":0.14,"c":"#10B981"},{"s":"BTC","k":"8.9k","usd":68500,"c":"#F97316"},
    {"s":"USDC","k":"10.4k","usd":1.00,"c":"#3B82F6"},{"s":"PROM","k":"9.2k","usd":1.00,"c":"#2DD4BF"},
    {"s":"XAU","k":"8.0k","usd":2640,"c":"#FACC15"},{"s":"NVDA","k":"9.8k","usd":138.5,"c":"#84CC16"},
    {"s":"CHF","k":"12.0k","usd":1.14,"c":"#93C5FD"},{"s":"EUR","k":"11.0k","usd":1.08,"c":"#38BDF8"},
    {"s":"GBP","k":"10.2k","usd":1.27,"c":"#60A5FA"},{"s":"JPY","k":"11.6k","usd":0.0066,"c":"#7DD3FC"},
    {"s":"COMPUTE","k":"8.5k","usd":2.40,"c":"#06B6D4"},{"s":"SOL","k":"10.9k","usd":215.0,"c":"#34D399"}
]

class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **kw): super().__init__(*a, directory="apps/shell", **kw)
    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        if u.path in ("/api/state", "/api/pulse"):
            q = urllib.parse.parse_qs(u.query)
            p = lib.prom_hydrate_state(int(q.get("seed",[1])[0])&255, int(q.get("bp",[8800])[0]), int(q.get("sybils",[24])[0]), int(q.get("watch",[1])[0]), int(q.get("glasses",[1])[0]))
            root_hex = "0x" + "".join(f"{b:02x}" for b in p.unit_root_prefix)
            body = json.dumps({
                "chainHeight": p.chain_height, "stateElements": p.state_elements, "parityBp": p.parity_equilibrium_bp,
                "bp": p.effective_presence_bp, "winners": p.locale_winners, "sybils": p.sybils_clamped,
                "mmrBytes": p.mmr_bytes, "prom": p.daily_prom_issuance, "uvt": p.uvt_envelope,
                "watch": p.watch_coupled, "glasses": p.glasses_coupled, "root": root_hex, "elements": ELEMENTS
            }).encode()
            self.send_response(200); self.send_header("Content-Type","application/json"); self.end_headers(); self.wfile.write(body)
        else:
            super().do_GET()

socketserver.TCPServer.allow_reuse_address = True
with socketserver.TCPServer(("127.0.0.1", 4173), Handler) as s:
    print("Promethean Data-Hydrated UI live at http://127.0.0.1:4173")
    s.serve_forever()
