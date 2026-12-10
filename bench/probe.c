// Common in-terminal probe: no GUI automation and no dependency on terminal internals.
#include <sys/socket.h>
#include <sys/un.h>
#include <sys/ioctl.h>
#include <termios.h>
#include <unistd.h>
#include <poll.h>
#include <time.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <errno.h>
static struct termios saved;
static void restore(void) { tcsetattr(0,TCSANOW,&saved); }
static uint64_t now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC,&t); return (uint64_t)t.tv_sec*1000000000+t.tv_nsec; }
static void emit(const char *message) {
 const char *path=getenv("LYN_BENCH_SOCKET"); if (!path) return;
 int s=socket(AF_UNIX,SOCK_DGRAM,0);struct sockaddr_un a={.sun_family=AF_UNIX};
 snprintf(a.sun_path,sizeof(a.sun_path),"%s",path);sendto(s,message,strlen(message),0,(void*)&a,sizeof(a));close(s);
}
static int write_all(const char *data,size_t n) { while(n) {ssize_t r=write(1,data,n);if(r<0){if(errno==EINTR)continue;return -1;}data+=r;n-=r;}return 0; }
static int query(uint64_t *elapsed) {
 char b[128]; size_t used=0;uint64_t start=now();write_all("\033[6n",4);
 while(now()-start<2000000000ULL && used<sizeof(b)) {
  struct pollfd p={.fd=0,.events=POLLIN};if(poll(&p,1,100)<=0)continue;
  ssize_t n=read(0,b+used,sizeof(b)-used);if(n<=0)break;used+=n;
  if(memchr(b,'R',used)){*elapsed=now()-start;return 1;}
 }
 return 0;
}
static int compare(const void*a,const void*b){uint64_t x=*(const uint64_t*)a,y=*(const uint64_t*)b;return (x>y)-(x<y);}
static void latency(const char *phase) {
 uint64_t times[1000],v;int count=0,errors=0;
 for(int i=0;i<1020;i++){
  // Alternating visible glyph + response fence. Response is a parser/PTY fence, NOT a presentation fence.
  write_all(i%2?"\rA":"\rB",2);
  if(query(&v)){if(i>=20)times[count++]=v;}else errors++;
  struct timespec pause={.tv_nsec=1000000};nanosleep(&pause,NULL);
 }
 qsort(times,count,sizeof(uint64_t),compare);char out[512];
 if(count)snprintf(out,sizeof(out),"{\"event\":\"latency\",\"phase\":\"%s\",\"count\":%d,\"errors\":%d,\"p50_us\":%.3f,\"p95_us\":%.3f,\"p99_us\":%.3f}",phase,count,errors,times[count/2]/1000.,times[(count-1)*95/100]/1000.,times[(count-1)*99/100]/1000.);
 else snprintf(out,sizeof(out),"{\"event\":\"latency\",\"error\":\"no DSR responses\"}");
 emit(out);
}
int main(void){
 if(tcgetattr(0,&saved)){perror("not a terminal");return 2;}atexit(restore);
 struct termios raw=saved;cfmakeraw(&raw);tcsetattr(0,TCSANOW,&raw);
 // Wait for the final configured grid, not the temporary pre-layout PTY dimensions.
 // LYN_BENCH_GRID=COLSxROWS picks the grid every terminal must reach (default 106x31).
 int want_cols=106,want_rows=31;const char*grid=getenv("LYN_BENCH_GRID");if(grid)sscanf(grid,"%dx%d",&want_cols,&want_rows);
 struct winsize initial;uint64_t deadline=now()+5000000000ULL;
 do { ioctl(0,TIOCGWINSZ,&initial);if(getenv("LYN_BENCH_ANY_GRID") || (initial.ws_col==want_cols && initial.ws_row==want_rows))break;usleep(1000); } while(now()<deadline);
 if(!getenv("LYN_BENCH_ANY_GRID") && (initial.ws_col!=want_cols || initial.ws_row!=want_rows)){emit("{\"event\":\"error\",\"message\":\"grid did not reach the configured size\"}");return 5;}
 uint64_t dt; if(!query(&dt)){emit("{\"event\":\"error\",\"message\":\"first DSR timed out\"}");return 3;}
 struct winsize ws;ioctl(0,TIOCGWINSZ,&ws);char out[200];
 snprintf(out,sizeof(out),"{\"event\":\"ready\",\"rows\":%u,\"cols\":%u,\"pid\":%d}",ws.ws_row,ws.ws_col,getpid());emit(out);
 // Exercise presentation before idle memory. Still retain ranges: macOS
 // graphics accounting varies substantially across launches on this machine.
 // LYN_BENCH_QUICK skips the warm-up and settling pauses: for comparing builds while
 // developing, never for published numbers.
 int quick=getenv("LYN_BENCH_QUICK")!=NULL;
 for(int i=0;i<(quick?20:200);i++) {
  write_all(i%2?"\rA":"\rB",2);
  if(!query(&dt)){emit("{\"event\":\"error\",\"message\":\"warmup DSR timed out\"}");return 6;}
  usleep(10000);
 }
 if(!quick)sleep(2);
 emit("{\"event\":\"idle\"}");if(!quick)sleep(1);
 latency("idle");
 // Identical retained line count and text width in every app; avoid wrapping at 80+ columns.
 const char *line="0123456789 abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ\r\n";
 uint64_t load_start=now();
 for(int i=0;i<20000;i++)write_all(line,strlen(line));
 if(!query(&dt)){emit("{\"event\":\"error\",\"message\":\"load fence timed out\"}");return 4;}
 snprintf(out,sizeof(out),"{\"event\":\"throughput\",\"bytes\":%zu,\"elapsed_ms\":%.3f}",20000*strlen(line),(now()-load_start)/1000000.);emit(out);
 if(!quick)sleep(2);
 emit("{\"event\":\"loaded\"}");latency("after_20k_lines");
 const char *stress=getenv("LYN_BENCH_STRESS_LINES");
 if(stress) {
  unsigned long lines=strtoul(stress,NULL,10);if(lines>10000000)lines=10000000;
  uint64_t stress_start=now();
  for(unsigned long i=0;i<lines;i++)write_all(line,strlen(line));
  if(!query(&dt)){emit("{\"event\":\"error\",\"message\":\"stress fence timed out\"}");return 7;}
  snprintf(out,sizeof(out),"{\"event\":\"stress_throughput\",\"lines\":%lu,\"bytes\":%zu,\"elapsed_ms\":%.3f}",lines,lines*strlen(line),(now()-stress_start)/1000000.);emit(out);
  sleep(2);emit("{\"event\":\"stress_loaded\"}");latency("after_stress");
 }
 emit("{\"event\":\"done\"}");sleep(1);return 0;
}
