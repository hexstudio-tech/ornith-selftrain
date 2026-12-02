// Phase 3b: dump, at the LAST token of each prompt, what every layer writes into the residual stream.
// Built against the existing llama.cpp build (llama.cpp itself is not recompiled):
//   g++ -O2 -std=c++17 scripts/act_dump.cpp -o build/act_dump -I ~/llama.cpp/include -I ~/llama.cpp/ggml/include \
//       -I ~/llama.cpp/common -L ~/llama.cpp/build/bin -lllama-common -lllama -lggml -lggml-base \
//       -Wl,-rpath,$HOME/llama.cpp/build/bin
// Usage: ACT_IN=prompts.txt ACT_OUT=acts.bin build/act_dump -m MODEL -ngl 99 -ncmoe 40 -c 2048 -b 2048 -ub 512
//   prompts.txt: one prompt per line, "\n" and "\\" escaped (llama-cvector-generator format).
// Output, per prompt and per layer il = 0..n_layer-1 (float32 unless noted), at the last token:
//   l_out[n_embd], attn[n_embd] (attn_output or linear_attn_out), shexp[n_embd] (ffn_shexp_gated),
//   moe[n_used][n_embd] (ffn_moe_weighted: each selected expert's weighted write), topk[n_used] (int32)
#include "arg.h"
#include "common.h"
#include "llama.h"
#include "ggml-backend.h"

#include <clocale>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <map>
#include <string>
#include <vector>

struct Dump {
    int n_embd = 0, n_used = 0;
    std::map<std::string, std::vector<char>> got;  // tensor name -> last-token bytes
};

static const char * KEEP[] = {"l_out-", "attn_output-", "linear_attn_out-", "ffn_shexp_gated-", "ffn_moe_weighted-",
                              "ffn_moe_topk-"};

static bool wanted(const char * name) {
    for (auto * k : KEEP) {
        if (strncmp(name, k, strlen(k)) == 0) return true;
    }
    return false;
}

static bool cb(struct ggml_tensor * t, bool ask, void * ud) {
    if (ask) return wanted(t->name) && !strchr(t->name, ' ');  // skip "(view)" copies of the same name
    auto * d = (Dump *) ud;
    // last token = last index of the highest non-trivial dim; tensors here are [n_embd, T], [n_embd, n_used, T], [n_used, T]
    // not ggml_n_dims: it drops trailing 1s, and the last layer keeps only 1 token
    const int tdim = strncmp(t->name, "ffn_moe_weighted-", 17) == 0 ? 2 : 1;
    const int64_t T = t->ne[tdim];
    if (T == 0) return true;  // earlier ubatches have no output rows in the last layer; the last ubatch fills it
    const size_t off = (T - 1) * t->nb[tdim];
    size_t row = 1;
    for (int i = 0; i < tdim; i++) row *= t->ne[i];
    row *= ggml_type_size(t->type);
    // rows must be contiguous inside the last-token slice
    bool ok = t->nb[0] == ggml_type_size(t->type);
    for (int i = 1; i < tdim; i++) ok = ok && t->nb[i] == t->nb[i - 1] * t->ne[i - 1];
    if (!ok) { fprintf(stderr, "non-contiguous %s\n", t->name); return true; }  // false would abort the graph
    if (off + row > ggml_nbytes(t)) {
        fprintf(stderr, "skip %s ne=[%lld,%lld,%lld] nb=[%zu,%zu,%zu] off=%zu row=%zu nbytes=%zu\n", t->name,
                (long long) t->ne[0], (long long) t->ne[1], (long long) t->ne[2], t->nb[0], t->nb[1], t->nb[2], off, row,
                ggml_nbytes(t));
        return true;
    }
    std::vector<char> buf(row);
    ggml_backend_tensor_get(t, buf.data(), off, row);
    d->got[t->name] = std::move(buf);
    return true;
}

static std::string unescape(const std::string & s) {
    std::string o;
    for (size_t i = 0; i < s.size(); i++) {
        if (s[i] == '\\' && i + 1 < s.size()) {
            char c = s[++i];
            o += c == 'n' ? '\n' : c;
        } else {
            o += s[i];
        }
    }
    return o;
}

int main(int argc, char ** argv) {
    std::setlocale(LC_NUMERIC, "C");
    const char * in = getenv("ACT_IN");
    const char * out = getenv("ACT_OUT");
    if (!in || !out) { fprintf(stderr, "set ACT_IN and ACT_OUT\n"); return 1; }

    common_params params;
    common_init();
    if (!common_params_parse(argc, argv, params, LLAMA_EXAMPLE_COMMON)) return 1;
    llama_backend_init();
    Dump d;
    params.cb_eval = cb;
    params.cb_eval_user_data = &d;
    params.warmup = false;
    auto init = common_init_from_params(params);
    auto * model = init->model();
    auto * ctx = init->context();
    if (!model || !ctx) return 1;
    const int n_layer = llama_model_n_layer(model);
    const int n_embd = llama_model_n_embd(model);

    std::ifstream f(in);
    FILE * fo = fopen(out, "wb");
    std::string line;
    int n = 0;
    while (std::getline(f, line)) {
        if (line.empty()) continue;
        d.got.clear();
        llama_memory_clear(llama_get_memory(ctx), true);
        auto toks = common_tokenize(ctx, unescape(line), false, true);
        common_batch batch = common_batch_get_one(ctx, toks);
        if (llama_process(ctx, LLAMA_PROCESS_TYPE_DECODE, batch.get())) { fprintf(stderr, "decode failed\n"); return 1; }
        // the dump layer count excludes the MTP block (never executed in the main pass)
        int n_dump = 0;
        while (d.got.count("l_out-" + std::to_string(n_dump))) n_dump++;
        if (n == 0) {
            int n_used = d.got["ffn_moe_topk-0"].size() / 4;
            int hdr[4] = {n_dump, n_embd, n_used, 0};
            fwrite(hdr, sizeof(int), 4, fo);
            d.n_used = n_used;
            fprintf(stderr, "layers %d (model says %d), n_embd %d, n_used %d\n", n_dump, n_layer, n_embd, n_used);
        }
        for (int il = 0; il < n_dump; il++) {
            auto L = std::to_string(il);
            // DeltaNet layers also name an inner [head_dim, heads, T] tensor "attn_output": prefer the projected output
            auto & a = d.got.count("linear_attn_out-" + L) ? d.got["linear_attn_out-" + L] : d.got["attn_output-" + L];
            for (auto * key : {"l_out-", "", "ffn_shexp_gated-", "ffn_moe_weighted-", "ffn_moe_topk-"}) {
                auto & v = *key ? d.got[key + L] : a;
                size_t want = strcmp(key, "ffn_moe_weighted-") == 0 ? (size_t) d.n_used * n_embd * 4
                            : strcmp(key, "ffn_moe_topk-") == 0     ? (size_t) d.n_used * 4
                                                                    : (size_t) n_embd * 4;
                if (v.size() != want) { fprintf(stderr, "layer %d %s: %zu bytes, want %zu\n", il, key, v.size(), want); return 1; }
                fwrite(v.data(), 1, v.size(), fo);
            }
        }
        if (++n % 20 == 0) fprintf(stderr, "%d prompts\n", n);
    }
    fclose(fo);
    fprintf(stderr, "done: %d prompts -> %s\n", n, out);
    llama_backend_free();
    return 0;
}
