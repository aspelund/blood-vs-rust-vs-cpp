// Diagnostic run only. Count exported allocator request traffic, not live bytes.
// Single-threaded executables. Excludes zone-specific calls and arenas.
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>
#include <unistd.h>
static _Atomic unsigned long long calls,bytes;
static void count(size_t n) { calls++; bytes+=n; }
static void *track_malloc(size_t n){count(n);return malloc(n);}
static void *track_calloc(size_t n,size_t width){count(n*width);return calloc(n,width);}
static void *track_realloc(void *ptr,size_t n){count(n);return realloc(ptr,n);}
#define INTERPOSE(name) __attribute__((used,section("__DATA,__interpose"))) \
static const struct {const void *replacement,*original;} hook_##name = {(const void*)track_##name,(const void*)name};
INTERPOSE(malloc)
INTERPOSE(calloc)
INTERPOSE(realloc)
__attribute__((destructor)) static void report(void){
    char buf[128];
    int n=snprintf(buf,sizeof buf,"requests %llu bytes %llu\n",atomic_load(&calls),atomic_load(&bytes));
    write(2,buf,n);
}
