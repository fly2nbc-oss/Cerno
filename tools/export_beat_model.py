"""One-off: the photo show's beat model, `src/show/beat_this_small0.onnx`.

"Beat This!" (Foscarin, Schlüter, Widmer, ISMIR 2024; code and weights MIT), checkpoint
`small0`, exported from the authors' own weights:

    git clone https://github.com/CPJKU/beat_this <dir>   # b95c8ab0c58c2d9fcfd40508ae8dffbc05ac4f5c
    pip install torch torchaudio einops rotary-embedding-torch soxr onnx onnxruntime onnxscript
    python tools/export_beat_model.py <dir> src/show/beat_this_small0.onnx

Input `spect` [1, 1500, 128] (30 s of the log-mel spectrogram, 50 frames a second), outputs
`beat` and `downbeat` [1, 1500], logits. The spectrogram and the peak picking are in Rust.
"""

import hashlib
import sys

import numpy as np
import onnx
import onnxruntime
import torch

sys.path.insert(0, sys.argv[1])
from beat_this.inference import load_model  # noqa: E402

FRAMES = 1500


class Logits(torch.nn.Module):
    def __init__(self, model):
        super().__init__()
        self.model = model

    def forward(self, spect):
        out = self.model(spect)
        return out["beat"], out["downbeat"]


model = Logits(load_model("small0")).eval()
torch.manual_seed(1)
spect = torch.rand(1, FRAMES, 128) * 5
with torch.inference_mode():
    want = [t.numpy() for t in model(spect)]
with torch.no_grad():
    torch.onnx.export(
        model,
        (spect,),
        sys.argv[2],
        input_names=["spect"],
        output_names=["beat", "downbeat"],
        opset_version=17,
        dynamo=False,
    )

# The exporter writes the same position tables into every layer: each only once, as a shared
# initializer (12.3 MB become 8.7).
graph = onnx.load(sys.argv[2])
names, kept, renamed = {}, [], {}
for node in graph.graph.node:
    if node.op_type != "Constant" or node.attribute[0].name != "value":
        kept.append(node)
        continue
    tensor = node.attribute[0].t
    key = (tensor.data_type, tuple(tensor.dims), onnx.numpy_helper.to_array(tensor).tobytes())
    if key not in names:
        names[key] = f"c{len(names)}"
        shared = onnx.TensorProto()
        shared.CopyFrom(tensor)
        shared.name = names[key]
        graph.graph.initializer.append(shared)
    renamed[node.output[0]] = names[key]
for node in kept:
    node.input[:] = [renamed.get(name, name) for name in node.input]
    node.doc_string = ""
del graph.graph.node[:]
graph.graph.node.extend(kept)
onnx.save(graph, sys.argv[2])
onnx.checker.check_model(sys.argv[2])
got = onnxruntime.InferenceSession(sys.argv[2]).run(None, {"spect": spect.numpy()})
print("largest difference", max(float(np.abs(a - b).max()) for a, b in zip(want, got)))
data = open(sys.argv[2], "rb").read()
print(len(data), "bytes, sha256", hashlib.sha256(data).hexdigest())
