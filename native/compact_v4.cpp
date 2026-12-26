// Streaming zlib C ABI wrapper. No C++ STL, exceptions, or internal Rust pointer.
#include "compact_v4.h"
#include <stdlib.h>
#include <zlib.h>
namespace { struct Context { z_stream stream; uint32_t mode; bool ended; }; }
static_assert(sizeof(CompactStepV4)==12);
extern "C" void* originai_compact_v4_create(uint32_t mode) noexcept {
    if(mode>2) return nullptr;
    auto* c=static_cast<Context*>(calloc(1,sizeof(Context)));
    if(!c) return nullptr;
    c->mode=mode==1?1:0;
    const int status=mode==1?inflateInit(&c->stream):deflateInit(&c->stream,mode==2?Z_DEFAULT_COMPRESSION:Z_BEST_SPEED);
    if(status!=Z_OK){free(c);return nullptr;}
    return c;
}
extern "C" void originai_compact_v4_destroy(void* context) noexcept {
    if(!context) return;
    auto* c=static_cast<Context*>(context);
    if(c->mode==0) deflateEnd(&c->stream); else inflateEnd(&c->stream);
    free(c);
}
extern "C" CompactStepV4 originai_compact_v4_step(void* context,
    const uint8_t* input,uint32_t input_len,uint8_t* output,uint32_t output_len,
    uint32_t finish) noexcept {
    if(!context||(!input&&input_len)||!output||!output_len||finish>1) return {0,0,2};
    auto* c=static_cast<Context*>(context);
    if(c->ended||(c->mode==1&&finish))return {0,0,2};
    auto& z=c->stream;
    z.next_in=const_cast<Bytef*>(input);z.avail_in=input_len;
    z.next_out=output;z.avail_out=output_len;
    const int result=c->mode==0?deflate(&z,finish?Z_FINISH:Z_NO_FLUSH):inflate(&z,Z_NO_FLUSH);
    const uint32_t used=input_len-z.avail_in,made=output_len-z.avail_out;
    // Inputs/outputs never retained beyond this call.
    z.next_in=nullptr;z.next_out=nullptr;z.avail_in=0;z.avail_out=0;
    if(result==Z_STREAM_END){c->ended=true;return {used,made,1};}
    if(result!=Z_OK&&result!=Z_BUF_ERROR)return {used,made,2};
    return {used,made,0};
}

