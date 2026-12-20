import argparse,json,signal,threading
from .api import validate,describe,Limits,Failure,EXIT

def main():
 parser=argparse.ArgumentParser(prog='smem-validate',description='Independent fixed-profile validator; no native backend or import authority.')
 parser.add_argument('profile',help='explicit profile ID, or profiles');parser.add_argument('input',nargs='?');parser.add_argument('--source');parser.add_argument('--source-profile',choices=['platform-source/0','platform-exchange/0']);parser.add_argument('--request');parser.add_argument('--max-bytes',type=int,default=64*1024*1024);parser.add_argument('--seconds',type=float,default=30)
 args=parser.parse_args()
 if args.profile=='profiles':
  if args.input is not None:parser.error('profiles takes no input')
  print(json.dumps(describe(),separators=(',',':')));return
 if args.input is None:parser.error('an explicit input is required')
 cancel=threading.Event();signal.signal(signal.SIGINT,lambda *_:cancel.set())
 try:l=Limits(input_bytes=args.max_bytes,seconds=args.seconds)
 except Failure:
  print('{"format":"smem.validator-error/1","code":"LIMIT_CONFIGURATION"}');raise SystemExit(3)
 result=validate(args.profile,args.input,l,cancel,args.source,args.source_profile,args.request);print(json.dumps(result,ensure_ascii=True,allow_nan=False,separators=(',',':')));raise SystemExit(EXIT[result['status']])
