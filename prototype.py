#!/usr/bin/env python3

import os
import requests
from hashlib import sha256
BASE_URL = 'http://192.168.0.1'

s = requests.Session()


def fetch_login(s: requests.Session):
    """fetch the login page to get the initial sessionToken cookie"""
    s.get(BASE_URL + '/common_page/login.html')


def login(s: requests.Session, pwd: bytes):
    """do the login thing"""
    res = s.post(BASE_URL + '/xml/setter.xml', data={
        'token': s.cookies.get_dict()['sessionToken'],  # for some reason the thing wants it duplicated in the request body
        'fun': 15,  # magic number, very fun
        'Username': 'NULL',
        'Password': sha256(pwd).hexdigest()
    })
    text_split = res.text.split(';')
    if len(text_split) == 2 and text_split[0] == 'successful':
        s.cookies.set('SID', text_split[1][4:])
    else:
        raise Exception('login failed')


fetch_login(s)
login(s, os.environ['CONNECTBOX_PWD'].encode())
print(s.cookies.get_dict())
rs = s.post(BASE_URL + '/xml/getter.xml', data={
        'token': s.cookies.get_dict()['sessionToken'],  # for some reason the thing wants it duplicated in the request body
        'fun': 123})
print(rs.headers)
print(rs.text)
