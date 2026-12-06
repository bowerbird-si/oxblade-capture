@php
    $obj = new stdClass;
    $obj->n = 1;
    $arr = ['n' => 1];
@endphp
@capture($f)
    [obj={{ $obj->n }}|arr={{ $arr['n'] }}]
@endcapture
@php
    $obj->n = 2;
    $arr['n'] = 2;
@endphp
{{ $f() }}
