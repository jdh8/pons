/* A POSIX stand-in for the Windows `kernel32.dll` calls EPBot's card play
 * makes.  Dev-only source for scripts/play-shims/epbot.py, which builds it
 * (`cc -shared -fPIC -Wl,-soname,kernel32.dll`) into ~/play-engines/epbot/;
 * never linked into pons.
 *
 * libEPBot.so (closed binary) runs Bridge Calculator's `bcalconsole` as a
 * child process for its double-dummy work, through P/Invoke on
 * `kernel32.dll`: CreatePipe, CreateProcess, PeekNamedPipe, ReadFile,
 * WriteFile, CloseHandle, TerminateProcess, WaitForSingleObject.  Here a
 * HANDLE is a file descriptor or a pid.  Environment:
 *   K32_CRLF    set: ReadFile turns LF into CRLF.  Required with the native
 *               Linux bcalconsole (EPBot parses Windows line ends); the shim
 *               sets it.
 *   K32_LOG     set: trace every call on stderr.
 *   K32_STDOFF  int index of hStdInput in STARTUPINFO (default 18).
 * Below this comment the file is the 2026-12-25 feasibility probe verbatim.
 */
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <unistd.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <sys/ioctl.h>
#include <sys/wait.h>
static int lg(void){static int v=-1; if(v<0) v=getenv("K32_LOG")!=0; return v;}
#define L(...) do{ if(lg()){fprintf(stderr,"[k32] " __VA_ARGS__);fputc('\n',stderr);} }while(0)
int CreatePipe(int*r,int*w,void*sa,int n){int p[2]; if(pipe2(p,O_CLOEXEC))return 0; *r=p[0];*w=p[1]; L("CreatePipe r=%d w=%d",*r,*w); return 1;}
int SetHandleInformation(int h,int m,int f){L("SetHandleInformation %d %d %d",h,m,f); return 1;}
int PeekNamedPipe(int h,char*b,int n,int*rd,int*av,int*left){int a=0; if(ioctl(h,FIONREAD,&a))return 0; if(rd)*rd=0; if(av)*av=a; if(left)*left=0;
  static int la=-1; if(a!=la){L("Peek %d buf=%p n=%d avail=%d",h,(void*)b,n,a);la=a;} return 1;}
int ReadFile(int h,char*b,int n,int*rd,void*o){int m=n/2; char*t=malloc(m); int g=read(h,t,m),r=g<0?-1:0;
  static int crlf=-1; if(crlf<0)crlf=getenv("K32_CRLF")!=0;
  for(int i=0;i<g;i++){ if(crlf&&t[i]=='\n'&&(i==0||t[i-1]!='\r'))b[r++]='\r'; b[r++]=t[i]; } free(t); if(rd)*rd=r<0?0:r; L("Read %d n=%d got=%d <<%.*s>>",h,n,r,r>0?r:0,b); return r>=0;}
int WriteFile(int h,char*b,int n,int*wr,void*o){L("Write %d n=%d raw first8=%016lx as char**: <<%.*s>>",h,n,*(unsigned long*)b,n,*(char**)b);
  /* EPBot declares lpBuffer as `ref string`, so it is a char** here */
  int r=write(h,*(char**)b,n); if(wr)*wr=r<0?0:r; return r>=0;}
int CreateProcess(char*app,char*cmd,int a,int b,int inh,int fl,int env,char*cwd,void*si,int*pi){
  L("CreateProcess app=%s cmd=%s cwd=%s",app?app:"(null)",cmd?cmd:"(null)",cwd?cwd:"(null)");
  if(lg()){int*q=si; for(int i=0;i<26;i++)fprintf(stderr,"%d ",q[i]); fputc('\n',stderr);}
  int in,out,err; int off=atoi(getenv("K32_STDOFF")?getenv("K32_STDOFF"):"18"); in=((int*)si)[off];out=((int*)si)[off+1];err=((int*)si)[off+2];
  /* split the command line on spaces, honouring double quotes */
  static char buf[8192]; snprintf(buf,sizeof buf,"%s",cmd?cmd:""); char*av[64];int n=0;
  if(app&&*app&&(!cmd||strncmp(cmd,app,strlen(app))))av[n++]=app;
  char*p=buf; while(*p&&n<63){while(*p==' ')p++; if(!*p)break; char*w=p; av[n++]=p; int q=0; while(*p&&(q||*p!=' ')){if(*p=='"')q=!q;else *w++=*p; p++;} if(*p)p++; *w=0;}
  av[n]=0; if(!n)return 0; for(int i=0;i<n;i++)L(" argv[%d]=%s",i,av[i]);
  pid_t c=vfork(); if(c<0)return 0; if(!c){dup2(in,0);dup2(out,1);if(err>0)dup2(err,2);execv(av[0],av);_exit(127);}
  if(pi){pi[0]=c;pi[1]=0;pi[2]=c;pi[3]=0;} return 1;}
int CreateProcessA(char*app,char*cmd,int a,int b,int inh,int fl,int env,char*cwd,void*si,int*pi){return CreateProcess(app,cmd,a,b,inh,fl,env,cwd,si,pi);}
/* pids and fds share the handle space here: only close plausible open pipe fds */
int CloseHandle(int h){ if(h<=2)return 1; char p[64],t[64]; snprintf(p,64,"/proc/self/fd/%d",h); int n=readlink(p,t,63); if(n>4&&!memcmp(t,"pipe",4)){close(h);} L("CloseHandle %d",h); return 1;}
int TerminateProcess(int p,int c){L("Terminate %d",p); if(p>1){kill(p,SIGKILL);waitpid(p,0,0);} return 1;}
int WaitForSingleObject(int p,int ms){L("Wait %d %d",p,ms); int st; for(int i=0;;i++){ if(waitpid(p,&st,WNOHANG)!=0)return 0; if(ms>=0&&i>=ms)return 258; usleep(1000);} }
int GetOverlappedResult(int h,void*o,int*n,int w){L("GetOverlapped");return 0;}
