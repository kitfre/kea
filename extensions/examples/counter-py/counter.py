from componentize_py_types import Err
from wit.exports.kea.extension_v0_1 import reducer as r


@r.guest
class Counter:
    def handle(self, req: r.Request) -> r.Reply:
        if req.state is not None and len(req.state) != 8:
            raise Err("invalid counter state")
        count = int.from_bytes(req.state or b"", "little")
        effect = r.Effect_None_()
        match req.hook:
            case r.Hook_Update(r.Event_Next()):
                count = (count + 1) % (1 << 64)
            case r.Hook_Update(r.Event_Reset()):
                count = 0
                effect = r.Effect_Notice("Counter reset")

        text = str(count) if req.viewport.columns < 12 else f"Count: {count}"
        return r.Reply(count.to_bytes(8, "little"), r.View(text, None, None, None), effect)
